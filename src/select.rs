//! Choosing a rope for a job: the smallest stock size whose working load covers the load.
//!
//! Rope is sold in stock sizes, by the millimetre across in metric countries and by the
//! quarter inch of girth in the old trade. For each size the breaking force is taken as the
//! lower of the figure built up from its yarns and the tables' guide, then cut by the knot or
//! splice and the use's factor.

use crate::construction::Kind;
use crate::design::{self, Hardness, Spec};
use crate::error::{positive, Error, Result};
use crate::fibre::Fibre;
use crate::knots::{Termination, Use};
use crate::strength;
use crate::units::{System, INCH};

/// The stock diameters a metric rope is sold in, m.
pub const METRIC_SIZES: [f64; 26] = [
    0.004, 0.005, 0.006, 0.008, 0.010, 0.012, 0.014, 0.016, 0.018, 0.020, 0.022, 0.024, 0.026,
    0.028, 0.030, 0.032, 0.036, 0.040, 0.044, 0.048, 0.052, 0.056, 0.060, 0.064, 0.072, 0.080,
];

/// The stock sizes in a system, as diameters in metres: millimetres for metric, girths from
/// half an inch to ten inches by the quarter for imperial.
pub fn stock_sizes(sys: System) -> Vec<f64> {
    match sys {
        System::Metric => METRIC_SIZES.to_vec(),
        System::Imperial => (2..=40)
            .map(|q| q as f64 * 0.25 * INCH / std::f64::consts::PI)
            .collect(),
    }
}

/// One stock size worked out for a job.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    /// Diameter, m.
    pub diameter: f64,
    /// Breaking force taken, N.
    pub breaking: f64,
    /// Working load after the end and the use, N.
    pub working: f64,
    /// Weight, kg/m.
    pub mass: f64,
}

/// What a job needs of a rope.
#[derive(Debug, Clone, Copy)]
pub struct Job<'a> {
    pub fibre: &'static Fibre,
    pub kind: Kind,
    pub hardness: Hardness,
    pub load: f64,
    pub end: Option<&'a Termination>,
    pub use_: &'a Use,
}

/// Work out one size for a job.
pub fn candidate(job: &Job, diameter: f64) -> Result<Candidate> {
    let mut spec = Spec::new(job.kind, job.fibre, diameter)?;
    spec.hardness = job.hardness;
    let d = design::design(&spec)?;
    let built = strength::breaking_force(&d.rope)?.force;
    let guide = strength::guide(job.fibre, job.kind, diameter)?;
    let breaking = built.min(guide);
    Ok(Candidate {
        diameter,
        breaking,
        working: crate::knots::working_load(breaking, job.end, job.use_),
        mass: d.geometry.mass,
    })
}

/// The smallest stock size that carries the load, and the sizes either side of it.
pub fn choose(job: &Job, sys: System) -> Result<(Candidate, Vec<Candidate>)> {
    positive("a working load", job.load)?;
    let sizes = stock_sizes(sys);
    let mut all = Vec::new();
    for &d in &sizes {
        if job.kind == Kind::Cable && d < 0.016 {
            continue;
        }
        all.push(candidate(job, d)?);
    }
    let i = all
        .iter()
        .position(|c| c.working >= job.load)
        .ok_or_else(|| {
            Error::range(format!(
                "no stock {} {} carries that load; split it between ropes or use a stronger fibre",
                job.fibre.name,
                job.kind.name()
            ))
        })?;
    let lo = i.saturating_sub(1);
    let hi = (i + 2).min(all.len());
    Ok((all[i].clone(), all[lo..hi].to_vec()))
}

/// The diameter of a rope of a fibre, construction and hardness that weighs a mass in
/// kilograms a metre, found by halving the range of sizes. Whole yarns make the weight rise
/// in small steps, so the answer is good to about one yarn.
pub fn size_for_weight(
    fibre: &'static Fibre,
    kind: Kind,
    hardness: Hardness,
    per_metre: f64,
) -> Result<f64> {
    positive("a weight a metre", per_metre)?;
    let weight = |d: f64| -> Result<f64> {
        let mut spec = Spec::new(kind, fibre, d)?;
        spec.hardness = hardness;
        Ok(design::design(&spec)?.geometry.mass)
    };
    let (mut lo, mut hi) = (0.003, 0.24);
    if per_metre < weight(lo)? || per_metre > weight(hi)? {
        return Err(Error::range(format!(
            "{:.3} kg a metre is outside the {} ropes a walk lays",
            per_metre, fibre.name
        )));
    }
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if weight(mid)? < per_metre {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(0.5 * (lo + hi))
}

/// The stock size nearest a diameter in a system.
pub fn nearest_stock(diameter: f64, sys: System) -> f64 {
    stock_sizes(sys)
        .into_iter()
        .min_by(|a, b| (a - diameter).abs().total_cmp(&(b - diameter).abs()))
        .expect("there are stock sizes")
}

/// One fibre an unknown rope might be.
#[derive(Debug, Clone, PartialEq)]
pub struct Likely {
    pub fibre: &'static Fibre,
    /// What a rope of the size in this fibre would weigh, kg/m.
    pub expected: f64,
    /// How far the measured weight is from it, as a fraction.
    pub off: f64,
}

/// The fibres a rope of a diameter and a measured weight a metre could be, nearest first. A
/// rope that floats or sinks rules out the fibres that do not.
pub fn identify(
    diameter: f64,
    per_metre: f64,
    kind: Kind,
    floats: Option<bool>,
) -> Result<Vec<Likely>> {
    positive("a weight a metre", per_metre)?;
    let mut out = Vec::new();
    for f in crate::fibre::all() {
        if floats.is_some_and(|fl| fl != f.floats) {
            continue;
        }
        let expected = design::design(&Spec::new(kind, f, diameter)?)?
            .geometry
            .mass;
        out.push(Likely {
            fibre: f,
            expected,
            off: per_metre / expected - 1.0,
        });
    }
    out.sort_by(|a, b| a.off.abs().total_cmp(&b.off.abs()));
    Ok(out)
}
