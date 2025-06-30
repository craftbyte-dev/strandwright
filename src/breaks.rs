//! Break tests: reading a test record and saying what it shows of a rope's strength.
//!
//! A sample of rope is pulled to breaking on the test bed, and where it broke matters as much
//! as the load. A break in the free length between the grips is the rope's own strength; a
//! break at a jaw was started by the grip and says the rope is at least that strong; a break
//! in a splice is the strength of the termination, not of the rope. A record is a CSV file
//! with a header naming the columns, each value written with its unit:
//!
//! ```text
//! sample,gauge,load,place,stretch
//! S1,1.5 m,38.2 kN,free,14%
//! S2,1.5 m,36.9 kN,jaw,13%
//! ```

use crate::error::{Error, Result};
use crate::units::{self, Dimension};

/// Where a sample broke.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// In the free length: the rope's own strength.
    Free,
    /// At a grip: the rope is at least this strong.
    Jaw,
    /// In a splice or other termination.
    Splice,
}

impl Place {
    /// Read a place.
    pub fn parse(text: &str) -> Result<Place> {
        match text.trim().to_ascii_lowercase().as_str() {
            "free" | "free length" | "middle" => Ok(Place::Free),
            "jaw" | "grip" | "clamp" => Ok(Place::Jaw),
            "splice" | "eye" | "termination" | "end" => Ok(Place::Splice),
            _ => Err(Error::Parse {
                what: "where a sample broke (free, jaw or splice)",
                text: text.to_string(),
            }),
        }
    }

    /// The name.
    pub fn name(self) -> &'static str {
        match self {
            Place::Free => "free",
            Place::Jaw => "jaw",
            Place::Splice => "splice",
        }
    }
}

/// One sample pulled to breaking.
#[derive(Debug, Clone, PartialEq)]
pub struct Test {
    pub sample: String,
    /// Gauge length between the grips, m.
    pub gauge: Option<f64>,
    /// Breaking load, N.
    pub load: f64,
    pub place: Place,
    /// Strain at break, as a fraction.
    pub stretch: Option<f64>,
}

fn cell<'a>(row: &'a [&'a str], at: Option<usize>) -> Option<&'a str> {
    at.and_then(|i| row.get(i))
        .map(|c| c.trim())
        .filter(|c| !c.is_empty())
}

/// Read a strain written as a percentage or as a length stretched over the gauge.
fn strain(text: &str, gauge: Option<f64>) -> Result<f64> {
    if text.trim().ends_with('%') {
        return units::percent(text);
    }
    let l = units::read(Dimension::Length, text)?;
    let g =
        gauge.ok_or_else(|| Error::spec("a stretch given as a length needs the gauge length"))?;
    Ok(l / g)
}

/// Read a test record from CSV text.
pub fn parse(text: &str) -> Result<Vec<Test>> {
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty() && !l.trim_start().starts_with('#'));
    let (_, header) = lines
        .next()
        .ok_or_else(|| Error::spec("the test record is empty"))?;
    let names: Vec<String> = header
        .split(',')
        .map(|h| h.trim().to_ascii_lowercase())
        .collect();
    let col = |want: &[&str]| names.iter().position(|n| want.contains(&n.as_str()));
    let load_at = col(&["load", "break", "breaking load"])
        .ok_or_else(|| Error::spec("the test record has no load column"))?;
    let (sample_at, gauge_at) = (col(&["sample", "id"]), col(&["gauge", "length"]));
    let (place_at, stretch_at) = (
        col(&["place", "where"]),
        col(&["stretch", "elongation", "strain"]),
    );
    let mut out = Vec::new();
    for (n, line) in lines {
        let row: Vec<&str> = line.split(',').collect();
        let at = |e: Error| Error::spec(format!("line {}: {e}", n + 1));
        let load = units::read_positive(Dimension::Force, cell(&row, Some(load_at)).unwrap_or(""))
            .map_err(at)?;
        let gauge = cell(&row, gauge_at)
            .map(|g| units::read_positive(Dimension::Length, g))
            .transpose()
            .map_err(at)?;
        out.push(Test {
            sample: cell(&row, sample_at)
                .map_or_else(|| format!("{}", out.len() + 1), str::to_string),
            gauge,
            load,
            place: cell(&row, place_at)
                .map(Place::parse)
                .transpose()
                .map_err(at)?
                .unwrap_or(Place::Free),
            stretch: cell(&row, stretch_at)
                .map(|s| strain(s, gauge))
                .transpose()
                .map_err(at)?,
        });
    }
    if out.is_empty() {
        return Err(Error::spec("the test record has no samples"));
    }
    Ok(out)
}

/// Read a test record from a file.
pub fn read(path: &std::path::Path) -> Result<Vec<Test>> {
    let text = std::fs::read_to_string(path).map_err(|e| Error::io(path, e))?;
    parse(&text).map_err(|e| Error::io(path, e))
}

/// The plain statistics of a set of loads.
#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub mean: f64,
    /// Sample standard deviation; nought for a single value.
    pub sd: f64,
    pub least: f64,
    pub most: f64,
}

impl Summary {
    /// The statistics of some values; none for none.
    pub fn of(values: &[f64]) -> Option<Summary> {
        if values.is_empty() {
            return None;
        }
        let n = values.len() as f64;
        let mean = values.iter().sum::<f64>() / n;
        let sd = if values.len() > 1 {
            (values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.0)).sqrt()
        } else {
            0.0
        };
        Some(Summary {
            count: values.len(),
            mean,
            sd,
            least: values.iter().copied().fold(f64::INFINITY, f64::min),
            most: values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        })
    }

    /// The coefficient of variation: the spread as a share of the mean.
    pub fn cv(&self) -> f64 {
        self.sd / self.mean
    }
}

/// The loads of the samples that broke at a place.
pub fn loads_at(tests: &[Test], place: Place) -> Vec<f64> {
    tests
        .iter()
        .filter(|t| t.place == place)
        .map(|t| t.load)
        .collect()
}

/// Samples more than three standard deviations from the mean of the free breaks, which are
/// worth a second look at the test bed.
pub fn outliers(tests: &[Test]) -> Vec<&Test> {
    let Some(s) = Summary::of(&loads_at(tests, Place::Free)) else {
        return Vec::new();
    };
    if s.sd == 0.0 {
        return Vec::new();
    }
    tests
        .iter()
        .filter(|t| t.place == Place::Free && (t.load - s.mean).abs() > 3.0 * s.sd)
        .collect()
}

/// One sided tolerance factors for a normal sample: the multiple of the standard deviation
/// below the mean under which no more than one rope in twenty falls, with nineteen chances
/// in twenty, by sample size.
const TOLERANCE: [(usize, f64); 17] = [
    (2, 26.26),
    (3, 7.656),
    (4, 5.144),
    (5, 4.203),
    (6, 3.708),
    (7, 3.399),
    (8, 3.187),
    (9, 3.031),
    (10, 2.911),
    (12, 2.736),
    (15, 2.566),
    (20, 2.396),
    (25, 2.292),
    (30, 2.220),
    (40, 2.125),
    (50, 2.065),
    (100, 1.927),
];

/// The tolerance factor for a sample of a size, interpolated in one over the root of the
/// size and falling to 1.645 for an endless sample; none for fewer than two.
pub fn tolerance_factor(n: usize) -> Option<f64> {
    if n < 2 {
        return None;
    }
    let x = |n: f64| 1.0 / n.sqrt();
    let mut xs: Vec<f64> = vec![0.0];
    let mut ks: Vec<f64> = vec![1.645];
    for &(m, k) in TOLERANCE.iter().rev() {
        xs.push(x(m as f64));
        ks.push(k);
    }
    Some(crate::numeric::interpolate(&xs, &ks, x(n as f64)))
}

/// The characteristic strength of the free breaks: the mean less the tolerance factor times
/// the standard deviation. Jaw breaks are counted in when there are too few free ones, since
/// the rope was at least that strong.
pub fn characteristic(tests: &[Test]) -> Option<f64> {
    let mut loads = loads_at(tests, Place::Free);
    if loads.len() < 3 {
        loads.extend(loads_at(tests, Place::Jaw));
    }
    let s = Summary::of(&loads)?;
    Some(s.mean - tolerance_factor(s.count)? * s.sd)
}

/// A two parameter Weibull distribution fitted to breaking loads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weibull {
    /// The shape: how tightly the loads bunch; ropes run from 10 to 40.
    pub shape: f64,
    /// The scale: the load below which 63 per cent of ropes break, N.
    pub scale: f64,
    /// How well the line fits the ranked points, 0 to 1.
    pub fit: f64,
}

impl Weibull {
    /// Fit to loads by median rank regression; needs three loads that are not all the same.
    pub fn fit(loads: &[f64]) -> Result<Weibull> {
        if loads.len() < 3 {
            return Err(Error::spec("a Weibull fit needs at least three breaks"));
        }
        let mut sorted = loads.to_vec();
        sorted.sort_by(f64::total_cmp);
        let n = sorted.len() as f64;
        let xs: Vec<f64> = sorted.iter().map(|v| v.ln()).collect();
        let ys: Vec<f64> = (1..=sorted.len())
            .map(|i| {
                let f = (i as f64 - 0.3) / (n + 0.4);
                (-(1.0 - f).ln()).ln()
            })
            .collect();
        let (slope, intercept, fit) = crate::numeric::fit_line(&xs, &ys)?;
        if slope <= 0.0 {
            return Err(Error::spec("the breaks give no Weibull fit"));
        }
        Ok(Weibull {
            shape: slope,
            scale: (-intercept / slope).exp(),
            fit,
        })
    }

    /// The load at which a share of ropes have broken.
    pub fn quantile(&self, share: f64) -> f64 {
        self.scale * (-(1.0 - share).ln()).powf(1.0 / self.shape)
    }

    /// The share of ropes that break below a load.
    pub fn share_below(&self, load: f64) -> f64 {
        1.0 - (-(load / self.scale).powf(self.shape)).exp()
    }
}

/// How a test record measures up to a stated minimum breaking force.
#[derive(Debug, Clone, PartialEq)]
pub struct Verdict {
    /// Every free and jaw break reached the minimum.
    pub every_break: bool,
    /// The characteristic strength reached the minimum, if there is one.
    pub characteristic: Option<bool>,
    /// Samples that fell short, by name.
    pub short: Vec<String>,
}

impl Verdict {
    /// True when the rope meets its minimum on every count there is.
    pub fn passes(&self) -> bool {
        self.every_break && self.characteristic.unwrap_or(true)
    }
}

/// Judge a record against a minimum breaking force in newtons. Splice breaks test the
/// termination, so they are left out.
pub fn verdict(tests: &[Test], minimum: f64) -> Verdict {
    let short: Vec<String> = tests
        .iter()
        .filter(|t| t.place != Place::Splice && t.load < minimum)
        .map(|t| t.sample.clone())
        .collect();
    Verdict {
        every_break: short.is_empty(),
        characteristic: characteristic(tests).map(|c| c >= minimum),
        short,
    }
}

/// The points of a Weibull plot for some loads: the log of each load against the log of the
/// log of its median rank's survival, which a Weibull distribution draws as a straight line.
pub fn weibull_points(loads: &[f64]) -> Vec<(f64, f64)> {
    let mut sorted = loads.to_vec();
    sorted.sort_by(f64::total_cmp);
    let n = sorted.len() as f64;
    sorted
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let f = (i as f64 + 1.0 - 0.3) / (n + 0.4);
            (v.ln(), (-(1.0 - f).ln()).ln())
        })
        .collect()
}

/// A Weibull plot of the free breaks as an SVG document, with the fitted line.
pub fn weibull_chart(title: &str, loads: &[f64]) -> Result<String> {
    let w = Weibull::fit(loads)?;
    let pts = weibull_points(loads);
    let (x0, x1) = (pts[0].0, pts[pts.len() - 1].0);
    let line = |x: f64| w.shape * (x - w.scale.ln());
    let mut chart =
        crate::svg::Chart::new(title, "log of the breaking load, N", "log log of survival");
    chart.y_from_zero = false;
    chart.add("breaks", pts);
    chart.add("fit", vec![(x0, line(x0)), (x1, line(x1))]);
    Ok(chart.render())
}

/// Two records compared: Welch's t test on their free breaks, which does not assume the two
/// spread alike.
#[derive(Debug, Clone, PartialEq)]
pub struct Comparison {
    /// The second record's mean less the first's, N.
    pub difference: f64,
    pub t: f64,
    /// Degrees of freedom by Welch and Satterthwaite.
    pub df: f64,
    /// The chance of a difference this large were the two ropes the same.
    pub p: f64,
}

/// Compare the free breaks of two records; each needs at least two.
pub fn compare(first: &[Test], second: &[Test]) -> Result<Comparison> {
    let a = Summary::of(&loads_at(first, Place::Free));
    let b = Summary::of(&loads_at(second, Place::Free));
    let (Some(a), Some(b)) = (a, b) else {
        return Err(Error::spec("each record needs free breaks to compare"));
    };
    if a.count < 2 || b.count < 2 {
        return Err(Error::spec(
            "each record needs at least two free breaks to compare",
        ));
    }
    let (va, vb) = (a.sd * a.sd / a.count as f64, b.sd * b.sd / b.count as f64);
    let se = (va + vb).sqrt();
    let difference = b.mean - a.mean;
    if se == 0.0 {
        let p = if difference == 0.0 { 1.0 } else { 0.0 };
        return Ok(Comparison {
            difference,
            t: 0.0,
            df: (a.count + b.count - 2) as f64,
            p,
        });
    }
    let t = difference / se;
    let df =
        (va + vb).powi(2) / (va * va / (a.count as f64 - 1.0) + vb * vb / (b.count as f64 - 1.0));
    Ok(Comparison {
        difference,
        t,
        df,
        p: crate::numeric::t_two_sided(t, df),
    })
}
