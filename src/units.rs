//! Quantities as ropemakers write them, read into the units the calculations use.
//!
//! Inside the crate lengths are metres, masses kilograms and forces newtons. A reader takes
//! a number followed by its unit, with or without a space between: `24 mm`, `120 fathom`,
//! `3.5t`. A bare number is refused, since a size without its unit is the commonest mistake
//! in an order.

use crate::error::{Error, Result};

/// Standard gravity in m/s2.
pub const G: f64 = 9.806_65;
/// One inch in metres.
pub const INCH: f64 = 0.0254;
/// One foot in metres.
pub const FOOT: f64 = 0.3048;
/// One fathom, six feet, in metres: coils and walks were measured in fathoms.
pub const FATHOM: f64 = 1.8288;
/// One pound in kilograms.
pub const POUND: f64 = 0.453_592_37;
/// One long ton, 2240 pounds, in kilograms.
pub const TON: f64 = 2240.0 * POUND;

/// The kinds of quantity the readers know.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dimension {
    Length,
    Mass,
    Force,
}

impl Dimension {
    /// Every dimension, in the order `convert` tries them.
    pub const ALL: [Dimension; 3] = [Dimension::Length, Dimension::Mass, Dimension::Force];

    /// What a quantity of this kind is called in messages.
    pub fn noun(self) -> &'static str {
        match self {
            Dimension::Length => "a length",
            Dimension::Mass => "a mass",
            Dimension::Force => "a force",
        }
    }

    /// The unit the calculations hold this kind in.
    pub fn base(self) -> &'static str {
        match self {
            Dimension::Length => "m",
            Dimension::Mass => "kg",
            Dimension::Force => "N",
        }
    }
}

/// The names a unit is written under and its size in the base unit.
type Unit = (&'static [&'static str], f64);

fn table(d: Dimension) -> &'static [Unit] {
    match d {
        Dimension::Length => &[
            (&["m", "metre", "metres", "meter", "meters"], 1.0),
            (&["mm"], 1e-3),
            (&["cm"], 1e-2),
            (&["km"], 1e3),
            (&["in", "inch", "inches"], INCH),
            (&["ft", "foot", "feet"], FOOT),
            (&["yd", "yard", "yards"], 0.9144),
            (&["fathom", "fathoms", "fm"], FATHOM),
            (&["cable", "cables"], 120.0 * FATHOM),
        ],
        Dimension::Mass => &[
            (&["kg"], 1.0),
            (&["g"], 1e-3),
            (&["t", "tonne", "tonnes"], 1e3),
            (&["lb", "lbs", "pound", "pounds"], POUND),
            (&["oz"], POUND / 16.0),
            (&["cwt"], 112.0 * POUND),
            (&["ton", "tons"], TON),
        ],
        Dimension::Force => &[
            (&["n"], 1.0),
            (&["dan"], 10.0),
            (&["kn"], 1e3),
            (&["kgf"], G),
            (&["tf", "tonne force"], 1e3 * G),
            (&["lbf"], POUND * G),
            (&["tonf", "ton force"], TON * G),
        ],
    }
}

/// Every unit a dimension knows, by its first name, with its size in the base unit.
pub fn units_of(d: Dimension) -> Vec<(&'static str, f64)> {
    table(d).iter().map(|(names, f)| (names[0], *f)).collect()
}

/// The size of one named unit of a dimension in the base unit, if the dimension has it.
pub fn factor(d: Dimension, unit: &str) -> Option<f64> {
    let key = normalise(unit);
    table(d)
        .iter()
        .find(|(names, _)| names.iter().any(|n| normalise(n) == key))
        .map(|&(_, f)| f)
}

/// Lower case with runs of spaces cut to one, so `tonne force` and `Tonne  Force` match.
fn normalise(unit: &str) -> String {
    unit.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

/// Split "24 mm" or "24mm" into the number and the unit text.
pub fn split_quantity(text: &str) -> Option<(f64, &str)> {
    let t = text.trim();
    let bytes = t.as_bytes();
    let end = t
        .char_indices()
        .find(|&(i, c)| {
            let sign = (c == '-' || c == '+') && (i == 0 || matches!(bytes[i - 1], b'e' | b'E'));
            let exponent = (c == 'e' || c == 'E')
                && i > 0
                && bytes[i - 1].is_ascii_digit()
                && t[i + 1..].starts_with(|n: char| n.is_ascii_digit() || n == '-' || n == '+');
            !(c.is_ascii_digit() || c == '.' || sign || exponent)
        })
        .map(|(i, _)| i)
        .unwrap_or(t.len());
    let (num, unit) = t.split_at(end);
    let value: f64 = num.parse().ok()?;
    value.is_finite().then_some((value, unit.trim()))
}

/// The largest size, in its base unit, any quantity may have: anything bigger is a slip of
/// the keyboard, and would overflow the sums that follow.
pub const LARGEST: f64 = 1e12;

/// Read a quantity of the given kind into its base unit.
pub fn read(d: Dimension, text: &str) -> Result<f64> {
    let (v, unit) = split_quantity(text).ok_or_else(|| Error::Parse {
        what: d.noun(),
        text: text.to_string(),
    })?;
    if unit.is_empty() {
        return Err(Error::Parse {
            what: d.noun(),
            text: format!("{text} (it needs a unit)"),
        });
    }
    let f = factor(d, unit).ok_or_else(|| Error::Unit {
        what: d.noun(),
        unit: unit.to_string(),
    })?;
    let base = v * f;
    if base.abs() > LARGEST {
        return Err(Error::range(format!(
            "{text} is too large to be {}",
            d.noun()
        )));
    }
    Ok(base)
}

/// Read a quantity that must be above zero.
pub fn read_positive(d: Dimension, text: &str) -> Result<f64> {
    let v = read(d, text)?;
    if v > 0.0 {
        Ok(v)
    } else {
        Err(Error::range(format!("{text} must be above zero")))
    }
}

/// A length in metres.
pub fn length(text: &str) -> Result<f64> {
    read(Dimension::Length, text)
}

/// A mass in kilograms.
pub fn mass(text: &str) -> Result<f64> {
    read(Dimension::Mass, text)
}

/// A force in newtons.
pub fn force(text: &str) -> Result<f64> {
    read(Dimension::Force, text)
}

/// Round for printing without ever showing "-0".
pub fn fixed(value: f64, decimals: usize) -> String {
    let s = format!("{value:.decimals$}");
    if s.starts_with('-') && s[1..].chars().all(|c| c == '0' || c == '.') {
        s[1..].to_string()
    } else {
        s
    }
}

/// The units a report is written in. Calculations are metric either way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum System {
    /// Millimetres, metres, kilograms and kilonewtons.
    #[default]
    Metric,
    /// Inches, fathoms, pounds and pounds force, as the old ropewalk books give them.
    Imperial,
}

impl System {
    /// Read "metric" or "imperial".
    pub fn parse(text: &str) -> Result<System> {
        match text.trim().to_ascii_lowercase().as_str() {
            "metric" | "si" => Ok(System::Metric),
            "imperial" | "british" => Ok(System::Imperial),
            _ => Err(Error::Parse {
                what: "a system of units (metric or imperial)",
                text: text.to_string(),
            }),
        }
    }

    /// The unit a report prints a quantity of this kind in, and the decimals it uses.
    pub fn unit(self, d: Dimension) -> (&'static str, usize) {
        match (self, d) {
            (System::Metric, Dimension::Length) => ("m", 2),
            (System::Metric, Dimension::Mass) => ("kg", 2),
            (System::Metric, Dimension::Force) => ("kN", 2),
            (System::Imperial, Dimension::Length) => ("fathom", 1),
            (System::Imperial, Dimension::Mass) => ("lb", 1),
            (System::Imperial, Dimension::Force) => ("lbf", 0),
        }
    }

    /// A value held in the base unit, expressed in this system's unit for its kind.
    pub fn value(self, d: Dimension, base: f64) -> f64 {
        let (unit, _) = self.unit(d);
        base / factor(d, unit).expect("every report unit is in its table")
    }

    /// A value held in the base unit, printed with this system's unit.
    pub fn show(self, d: Dimension, base: f64) -> String {
        let (unit, decimals) = self.unit(d);
        format!("{} {unit}", fixed(self.value(d, base), decimals))
    }
}
