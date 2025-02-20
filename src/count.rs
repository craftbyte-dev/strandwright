//! Yarn counts: the same fineness written every way the trades write it, and the weights and
//! lengths a count ties together.
//!
//! A count is fixed at a standard moisture. Natural fibres take up water from the air, so a
//! yarn weighed damp reads coarser than it is and one weighed from the drying oven finer; the
//! commercial count adds the fibre's standard regain to the oven dry weight.

use crate::error::{positive, Result};
use crate::units::{self, Dimension};

/// One way of writing a count.
#[derive(Debug, Clone, PartialEq)]
pub struct Count {
    /// The unit as it is written.
    pub unit: &'static str,
    /// The count in that unit.
    pub value: f64,
    /// Who writes it this way.
    pub used_by: &'static str,
}

/// The systems a count is listed in, with who uses each.
const SYSTEMS: &[(&str, &str)] = &[
    ("tex", "the international count, grams a kilometre"),
    ("dtex", "synthetic filament makers"),
    ("ktex", "rope yarn and strand specifications"),
    ("den", "the silk and older synthetic trade"),
    ("m/kg", "cordage makers' runnage"),
    ("ft/lb", "the old British and American rope yarn runnage"),
    ("Nm", "the metric count of the spinning mills"),
    ("Ne", "the English cotton count, 840 yard hanks a pound"),
    ("lea", "linen and hemp, 300 yard leas a pound"),
];

/// A count in tex, written in every system the trades use.
pub fn every_way(tex: f64) -> Result<Vec<Count>> {
    positive("a yarn count", tex)?;
    Ok(SYSTEMS
        .iter()
        .map(|&(unit, used_by)| Count {
            unit,
            value: units::from_base(Dimension::LinearDensity, tex, unit)
                .expect("every listed count is in the units table"),
            used_by,
        })
        .collect())
}

/// The length in metres of a mass of yarn in kilograms at a count in tex.
pub fn length_of(mass: f64, tex: f64) -> Result<f64> {
    positive("a yarn count", tex)?;
    Ok(mass / (tex * 1e-6))
}

/// The mass in kilograms of a length of yarn in metres at a count in tex.
pub fn mass_of(length: f64, tex: f64) -> Result<f64> {
    positive("a yarn count", tex)?;
    Ok(length * tex * 1e-6)
}

/// The count of a skein from its length in metres and mass in kilograms, as a mill tests it.
pub fn from_skein(length: f64, mass: f64) -> Result<f64> {
    positive("a skein length", length)?;
    positive("a skein mass", mass)?;
    Ok(mass / length * 1e6)
}

/// The commercial count from an oven dry count: the dry weight with the standard regain put
/// back.
pub fn commercial(dry_tex: f64, regain: f64) -> f64 {
    dry_tex * (1.0 + regain)
}

/// The count a yarn would show at the standard regain, from a count measured at another
/// moisture content, both as fractions of the dry weight.
pub fn corrected(measured_tex: f64, measured_regain: f64, standard_regain: f64) -> f64 {
    measured_tex / (1.0 + measured_regain) * (1.0 + standard_regain)
}

/// The count of several ends twisted or laid together, each of a count in tex, before the
/// twist takes up any length.
pub fn folded(counts: &[f64]) -> f64 {
    counts.iter().sum()
}

/// The resultant count of ends folded together and twisted, given how much longer the ends
/// are than the folded yarn: the take up adds weight to every metre.
pub fn resultant(counts: &[f64], take_up: f64) -> f64 {
    folded(counts) * take_up
}
