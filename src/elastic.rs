//! How a rope stretches: load against extension, the energy it soaks up, and the force when a
//! falling weight is caught on it.
//!
//! A new laid rope stretches more than its fibre does, since the load first pulls the
//! strands closer round the rope's axis. Its load and strain follow a curve that starts soft
//! and stiffens: the strain goes as the load to a power below one,
//!
//! ```text
//! strain = strain at break x (load / breaking load) ^ p
//! ```
//!
//! with p near two thirds for the bast and leaf fibres, three quarters for nylon and polyester
//! and nearly one for the stiff high modulus fibres.

use crate::error::{fraction, not_negative, positive, Error, Result};
use crate::fibre::Fibre;
use crate::numeric;
use crate::rope::Geometry;
use crate::walk;

/// The curve a rope's load and strain follow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Curve {
    /// The breaking force, N.
    pub breaking: f64,
    /// Strain at break, as a fraction.
    pub strain: f64,
    /// The power the strain goes as.
    pub power: f64,
}

/// The power a fibre's rope curve goes as.
pub fn power(fibre: &Fibre) -> f64 {
    if fibre.is_staple() {
        0.65
    } else if fibre.elongation < 0.05 {
        0.9
    } else {
        0.75
    }
}

/// A new rope's strain at break: the fibre's own, plus the construction closing up, which is
/// three tenths of the extra yarn the twist puts into each metre of rope.
pub fn strain_at_break(fibre: &Fibre, g: &Geometry) -> f64 {
    fibre.elongation + 0.3 * (walk::contraction(g) - 1.0)
}

impl Curve {
    /// The curve of a rope of a fibre and geometry with a breaking force.
    pub fn of(fibre: &Fibre, g: &Geometry, breaking: f64) -> Result<Curve> {
        Curve::new(breaking, strain_at_break(fibre, g), power(fibre))
    }

    /// A curve from its three figures.
    pub fn new(breaking: f64, strain: f64, power: f64) -> Result<Curve> {
        positive("a breaking force", breaking)?;
        positive("a strain at break", strain)?;
        if !(power > 0.2 && power <= 1.0) {
            return Err(Error::range(format!(
                "a curve's power must lie between 0.2 and 1, not {power}"
            )));
        }
        Ok(Curve {
            breaking,
            strain,
            power,
        })
    }

    /// Strain at a load, N.
    pub fn strain_at(&self, load: f64) -> f64 {
        let r = (load / self.breaking).clamp(0.0, 1.0);
        self.strain * r.powf(self.power)
    }

    /// Load at a strain.
    pub fn load_at(&self, strain: f64) -> f64 {
        let r = (strain / self.strain).clamp(0.0, 1.0);
        self.breaking * r.powf(1.0 / self.power)
    }

    /// Stiffness at a load: newtons for each unit of strain, the slope of the curve.
    pub fn stiffness_at(&self, load: f64) -> f64 {
        let r = (load / self.breaking).clamp(1e-9, 1.0);
        self.breaking / (self.strain * self.power * r.powf(self.power - 1.0))
    }

    /// Energy a metre of rope stores when stretched to a load, joules a metre.
    pub fn energy_to(&self, load: f64) -> f64 {
        let e = self.strain_at(load);
        let p = 1.0 / self.power;
        // the integral of the load over the strain, in closed form
        self.breaking * self.strain / (1.0 + p) * (e / self.strain).powf(1.0 + p)
    }

    /// Energy a metre of rope stores up to breaking.
    pub fn energy_to_break(&self) -> f64 {
        self.energy_to(self.breaking)
    }
}

/// The stretch in metres of a length of rope under a load.
pub fn stretch(curve: &Curve, length: f64, load: f64) -> Result<f64> {
    positive("a rope length", length)?;
    not_negative("a load", load)?;
    Ok(curve.strain_at(load) * length)
}

/// The peak force when a mass in kilograms falls a height in metres before a rope of a length
/// catches it: the rope takes up the fall's energy and the further fall as it stretches.
/// Returns none when the rope would break.
pub fn arrest(curve: &Curve, length: f64, mass: f64, fall: f64) -> Result<Option<f64>> {
    positive("a rope length", length)?;
    positive("a falling mass", mass)?;
    not_negative("a fall", fall)?;
    let w = mass * crate::units::G;
    let spare =
        |load: f64| length * curve.energy_to(load) - w * (fall + curve.strain_at(load) * length);
    if spare(curve.breaking) < 0.0 {
        return Ok(None);
    }
    numeric::root("the arresting force", spare, w, curve.breaking).map(Some)
}

/// The share of its stretch a rope gives back when the load comes off, the rest staying in as
/// it beds down: most of a new natural rope's first stretch never comes back.
pub fn recovery(fibre: &Fibre) -> f64 {
    if fibre.is_staple() {
        0.5
    } else {
        0.85
    }
}

/// The permanent stretch after a load, m, for a length of new rope.
pub fn set(curve: &Curve, fibre: &Fibre, length: f64, load: f64) -> Result<f64> {
    let r = fraction("a recovery", recovery(fibre))?;
    Ok(stretch(curve, length, load)? * (1.0 - r))
}
