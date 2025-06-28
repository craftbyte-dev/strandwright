//! Quantities as ropemakers write them, read into the units the calculations use.
//!
//! Inside the crate lengths are metres, masses kilograms, forces newtons, the fineness of a
//! yarn tex (grams a kilometre), twist turns a metre and tenacity newtons a tex. A reader
//! takes a number followed by its unit, with or without a space between: `24 mm`,
//! `120 fathom`, `3.5t`, `3600 dtex`. A bare number is refused, since a size without its unit
//! is the commonest mistake in an order.
//!
//! Some yarn counts run the other way, length for a weight: a metric count of `Nm 8` is eight
//! metres to the gram, and the old rope yarn runnage `300 ft/lb` three hundred feet to the
//! pound. The readers turn those round, so a finer yarn always has the smaller tex.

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
/// One yard in metres: the cotton and linen hanks were counted in yards.
pub const YARD: f64 = 0.9144;

/// The kinds of quantity the readers know.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dimension {
    Length,
    Mass,
    Force,
    LinearDensity,
    Twist,
    Tenacity,
    Speed,
    Rotation,
    Time,
    Energy,
}

impl Dimension {
    /// Every dimension, in the order `convert` tries them.
    pub const ALL: [Dimension; 10] = [
        Dimension::Length,
        Dimension::Mass,
        Dimension::Force,
        Dimension::LinearDensity,
        Dimension::Twist,
        Dimension::Tenacity,
        Dimension::Speed,
        Dimension::Rotation,
        Dimension::Time,
        Dimension::Energy,
    ];

    /// What a quantity of this kind is called in messages.
    pub fn noun(self) -> &'static str {
        match self {
            Dimension::Length => "a length",
            Dimension::Mass => "a mass",
            Dimension::Force => "a force",
            Dimension::LinearDensity => "a yarn count",
            Dimension::Twist => "a twist",
            Dimension::Tenacity => "a tenacity",
            Dimension::Speed => "a speed",
            Dimension::Rotation => "a turning speed",
            Dimension::Time => "a time",
            Dimension::Energy => "an energy",
        }
    }

    /// The unit the calculations hold this kind in.
    pub fn base(self) -> &'static str {
        match self {
            Dimension::Length => "m",
            Dimension::Mass => "kg",
            Dimension::Force => "N",
            Dimension::LinearDensity => "tex",
            Dimension::Twist => "tpm",
            Dimension::Tenacity => "N/tex",
            Dimension::Speed => "m/s",
            Dimension::Rotation => "rpm",
            Dimension::Time => "s",
            Dimension::Energy => "J",
        }
    }
}

/// One unit: the names it is written under and its size in the base unit. An inverse unit
/// is a length for a weight, so the base value is its size divided by the number given.
#[derive(Debug, Clone, Copy)]
struct Unit {
    names: &'static [&'static str],
    size: f64,
    inverse: bool,
}

const fn u(names: &'static [&'static str], size: f64) -> Unit {
    Unit {
        names,
        size,
        inverse: false,
    }
}

const fn per(names: &'static [&'static str], size: f64) -> Unit {
    Unit {
        names,
        size,
        inverse: true,
    }
}

fn table(d: Dimension) -> &'static [Unit] {
    match d {
        Dimension::Length => {
            const {
                &[
                    u(&["m", "metre", "metres", "meter", "meters"], 1.0),
                    u(&["mm"], 1e-3),
                    u(&["cm"], 1e-2),
                    u(&["km"], 1e3),
                    u(&["in", "inch", "inches"], INCH),
                    u(&["ft", "foot", "feet"], FOOT),
                    u(&["yd", "yard", "yards"], 0.9144),
                    u(&["fathom", "fathoms", "fm"], FATHOM),
                    u(&["cable", "cables"], 120.0 * FATHOM),
                ]
            }
        }
        Dimension::Mass => {
            const {
                &[
                    u(&["kg"], 1.0),
                    u(&["g"], 1e-3),
                    u(&["t", "tonne", "tonnes"], 1e3),
                    u(&["lb", "lbs", "pound", "pounds"], POUND),
                    u(&["oz"], POUND / 16.0),
                    u(&["cwt"], 112.0 * POUND),
                    u(&["ton", "tons"], TON),
                ]
            }
        }
        Dimension::Force => {
            const {
                &[
                    u(&["n"], 1.0),
                    u(&["dan"], 10.0),
                    u(&["kn"], 1e3),
                    u(&["kgf"], G),
                    u(&["tf", "tonne force"], 1e3 * G),
                    u(&["lbf"], POUND * G),
                    u(&["tonf", "ton force"], TON * G),
                ]
            }
        }
        Dimension::LinearDensity => {
            const {
                &[
                    u(&["tex", "g/km"], 1.0),
                    u(&["dtex", "decitex"], 0.1),
                    u(&["ktex", "g/m"], 1e3),
                    u(&["kg/m"], 1e6),
                    u(&["kg/100m", "kg/100 m"], 1e4),
                    u(&["lb/fathom"], 1e6 * POUND / FATHOM),
                    u(&["lb/ft"], 1e6 * POUND / FOOT),
                    u(&["lb/100ft", "lb/100 ft"], 1e4 * POUND / FOOT),
                    u(&["den", "denier"], 1.0 / 9.0),
                    per(&["m/kg", "runnage"], 1e6),
                    per(&["nm", "m/g"], 1e3),
                    per(&["ne", "cotton count"], 1e6 * POUND / (840.0 * YARD)),
                    per(&["lea", "linen lea"], 1e6 * POUND / (300.0 * YARD)),
                    per(&["ft/lb"], 1e6 * POUND / FOOT),
                    per(&["yd/lb"], 1e6 * POUND / YARD),
                ]
            }
        }
        Dimension::Twist => {
            const {
                &[
                    u(&["tpm", "turns/m", "t/m"], 1.0),
                    u(&["tpcm", "turns/cm"], 100.0),
                    u(&["tpi", "turns/in"], 1.0 / INCH),
                    u(&["tpf", "turns/ft"], 1.0 / FOOT),
                    u(&["turns/fathom"], 1.0 / FATHOM),
                ]
            }
        }
        Dimension::Tenacity => {
            const {
                &[
                    u(&["n/tex"], 1.0),
                    u(&["cn/tex"], 1e-2),
                    u(&["mn/tex"], 1e-3),
                    u(&["gf/den", "g/den", "gpd"], 1e-3 * G * 9.0),
                    u(&["km", "rkm"], 1e-3 * G),
                ]
            }
        }
        Dimension::Speed => {
            const {
                &[
                    u(&["m/s"], 1.0),
                    u(&["m/min"], 1.0 / 60.0),
                    u(&["m/h"], 1.0 / 3600.0),
                    u(&["ft/min", "fpm"], FOOT / 60.0),
                    u(&["ft/s"], FOOT),
                    u(&["fathom/min"], FATHOM / 60.0),
                ]
            }
        }
        Dimension::Rotation => {
            const {
                &[
                    u(&["rpm", "rev/min", "r/min"], 1.0),
                    u(&["rps", "rev/s"], 60.0),
                    u(&["rph", "rev/h"], 1.0 / 60.0),
                ]
            }
        }
        Dimension::Time => {
            const {
                &[
                    u(&["s", "sec", "second", "seconds"], 1.0),
                    u(&["min", "minute", "minutes"], 60.0),
                    u(&["h", "hr", "hour", "hours"], 3600.0),
                    u(&["day", "days", "d"], 86_400.0),
                ]
            }
        }
        Dimension::Energy => {
            const {
                &[
                    u(&["j"], 1.0),
                    u(&["kj"], 1e3),
                    u(&["ft lbf", "ft lb"], FOOT * POUND * G),
                    u(&["kgf m"], G),
                ]
            }
        }
    }
}

/// Every unit a dimension knows, by its first name, with its size in the base unit.
/// An inverse unit lists the base value of one of it, as any other unit does.
pub fn units_of(d: Dimension) -> Vec<(&'static str, f64)> {
    table(d).iter().map(|x| (x.names[0], x.size)).collect()
}

fn find(d: Dimension, unit: &str) -> Option<Unit> {
    let key = normalise(unit);
    table(d)
        .iter()
        .find(|x| x.names.iter().any(|n| normalise(n) == key))
        .copied()
}

/// The size of one named unit of a dimension in the base unit, if the dimension has it.
pub fn factor(d: Dimension, unit: &str) -> Option<f64> {
    find(d, unit).map(|x| x.size)
}

/// True when a unit counts length for weight, as `Nm` and `ft/lb` do.
pub fn is_inverse(d: Dimension, unit: &str) -> bool {
    find(d, unit).is_some_and(|x| x.inverse)
}

/// A number in a unit, turned into the base unit.
pub fn to_base(d: Dimension, value: f64, unit: &str) -> Option<f64> {
    let x = find(d, unit)?;
    Some(if x.inverse {
        x.size / value
    } else {
        value * x.size
    })
}

/// A value in the base unit, turned into a number in the given unit.
pub fn from_base(d: Dimension, base: f64, unit: &str) -> Option<f64> {
    let x = find(d, unit)?;
    Some(if x.inverse {
        x.size / base
    } else {
        base / x.size
    })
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
    let x = find(d, unit).ok_or_else(|| Error::Unit {
        what: d.noun(),
        unit: unit.to_string(),
    })?;
    if x.inverse && v <= 0.0 {
        return Err(Error::range(format!("{text}: a count must be above zero")));
    }
    let base = if x.inverse { x.size / v } else { v * x.size };
    if base.abs() > LARGEST || (x.inverse && base < 1.0 / LARGEST) {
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

/// A yarn count in tex.
pub fn tex(text: &str) -> Result<f64> {
    read_positive(Dimension::LinearDensity, text)
}

/// A twist in turns a metre.
pub fn twist(text: &str) -> Result<f64> {
    read(Dimension::Twist, text)
}

/// A tenacity in newtons a tex.
pub fn tenacity(text: &str) -> Result<f64> {
    read_positive(Dimension::Tenacity, text)
}

/// A time in seconds.
pub fn time(text: &str) -> Result<f64> {
    read(Dimension::Time, text)
}

/// The size of a rope, as its diameter in metres. A rope is ordered by its diameter (`24 mm`)
/// or, in the old way, by its girth (`3 in circ`, `3 inch circumference`); a girth is read
/// as pi diameters, which is what a tape round a firm laid rope gives.
pub fn size(text: &str) -> Result<f64> {
    let t = text.trim();
    let lower = t.to_ascii_lowercase();
    for tail in [
        " circumference",
        " circ",
        " girth",
        "circ",
        " c",
        " dia",
        " diameter",
    ] {
        if let Some(head) = lower.strip_suffix(tail) {
            let around = !tail.contains("dia");
            let v = read_positive(Dimension::Length, &t[..head.len()])?;
            return Ok(if around { v / std::f64::consts::PI } else { v });
        }
    }
    read_positive(Dimension::Length, t)
}

/// An angle in degrees, written bare or with "deg", returned in radians. Angles are the one
/// quantity read without a unit, since a ropemaker gives them in degrees and nothing else.
pub fn degrees(text: &str) -> Result<f64> {
    let t = text.trim();
    let t = t
        .strip_suffix("degrees")
        .or_else(|| t.strip_suffix("degree"))
        .or_else(|| t.strip_suffix("deg"))
        .unwrap_or(t)
        .trim();
    let v: f64 = t.parse().map_err(|_| Error::Parse {
        what: "an angle in degrees",
        text: text.to_string(),
    })?;
    if !v.is_finite() || v.abs() > 360.0 {
        return Err(Error::range(format!("{text} is not an angle")));
    }
    Ok(v.to_radians())
}

/// A share written as a percentage, as `12%` or `2.5 %`, returned as a fraction. The sign is
/// required, so a bare 12 is never taken for twelve hundred per cent.
pub fn percent(text: &str) -> Result<f64> {
    let bad = || Error::Parse {
        what: "a percentage, as 12%",
        text: text.to_string(),
    };
    let v: f64 = text
        .trim()
        .strip_suffix('%')
        .ok_or_else(bad)?
        .trim()
        .parse()
        .map_err(|_| bad())?;
    if !v.is_finite() {
        return Err(bad());
    }
    Ok(v / 100.0)
}

/// Read a quantity in whichever dimension knows its unit, and express it in another unit
/// of the same dimension. Returns the value and the dimension it was read as.
pub fn convert(quantity: &str, unit: &str) -> Result<(f64, Dimension)> {
    for d in Dimension::ALL {
        if let Ok(v) = read(d, quantity) {
            let out = from_base(d, v, unit).ok_or_else(|| {
                Error::range(format!(
                    "{quantity} is {} and {unit:?} is not a unit of one",
                    d.noun()
                ))
            })?;
            if !out.is_finite() {
                return Err(Error::range(format!("{quantity} has no value in {unit}")));
            }
            return Ok((out, d));
        }
    }
    let unit_text = split_quantity(quantity).map(|(_, u)| u).unwrap_or("");
    Err(Error::Unit {
        what: "any quantity",
        unit: unit_text.to_string(),
    })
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
            (System::Metric, Dimension::LinearDensity) => ("tex", 0),
            (System::Imperial, Dimension::LinearDensity) => ("ft/lb", 0),
            (System::Metric, Dimension::Twist) => ("tpm", 1),
            (System::Imperial, Dimension::Twist) => ("tpf", 2),
            (_, Dimension::Tenacity) => ("cN/tex", 1),
            (System::Metric, Dimension::Speed) => ("m/min", 1),
            (System::Imperial, Dimension::Speed) => ("ft/min", 0),
            (_, Dimension::Rotation) => ("rpm", 0),
            (_, Dimension::Time) => ("min", 1),
            (System::Metric, Dimension::Energy) => ("kJ", 2),
            (System::Imperial, Dimension::Energy) => ("ft lbf", 0),
        }
    }

    /// A value held in the base unit, expressed in this system's unit for its kind.
    pub fn value(self, d: Dimension, base: f64) -> f64 {
        let (unit, _) = self.unit(d);
        from_base(d, base, unit).expect("every report unit is in its table")
    }

    /// A rope's size, given its diameter in metres: millimetres across in metric, inches
    /// round in imperial as the old tables give it.
    pub fn size(self, diameter: f64) -> String {
        match self {
            System::Metric => format!("{} mm", fixed(diameter * 1e3, 1)),
            System::Imperial => format!(
                "{} in circ",
                fixed(diameter * std::f64::consts::PI / INCH, 2)
            ),
        }
    }

    /// A value held in the base unit, printed with this system's unit.
    pub fn show(self, d: Dimension, base: f64) -> String {
        let (unit, decimals) = self.unit(d);
        format!("{} {unit}", fixed(self.value(d, base), decimals))
    }
}
