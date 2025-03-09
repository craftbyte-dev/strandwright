//! Reading an existing rope: its lay angle and hardness from what a tape and a rule show.
//!
//! To match an old rope, a ropemaker girths it and measures along it over a number of lays,
//! counting the ridges of one strand. From the diameter and the lay length the angle the
//! strands lie at follows, and from the angle how hard the rope was laid.

use std::f64::consts::{PI, TAU};

use crate::design::Hardness;
use crate::error::{positive, Error, Result};
use crate::packing::CLOSING;

/// What a measured rope shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Measured {
    pub strands: usize,
    /// Diameter, m.
    pub diameter: f64,
    /// Length along the rope of one turn of a strand, m.
    pub lay: f64,
    /// Angle of the strands at their centres, radians.
    pub angle: f64,
    /// Diameter of each strand, m.
    pub strand: f64,
    /// Radius the strands' centres wind at, m.
    pub radius: f64,
}

impl Measured {
    /// Strand length for each metre of rope.
    pub fn take_up(&self) -> f64 {
        1.0 / self.angle.cos()
    }

    /// Lay length over diameter.
    pub fn ratio(&self) -> f64 {
        self.lay / self.diameter
    }

    /// The hardness whose lay angle is nearest.
    pub fn hardness(&self) -> Hardness {
        let deg = self.angle.to_degrees();
        *Hardness::ALL
            .iter()
            .min_by(|a, b| {
                (a.lay_degrees() - deg)
                    .abs()
                    .total_cmp(&(b.lay_degrees() - deg).abs())
            })
            .expect("there are hardnesses")
    }

    /// Turns of the lay in a length of rope.
    pub fn turns_in(&self, length: f64) -> f64 {
        length / self.lay
    }
}

/// A rope of `strands` strands, `diameter` across, whose strands each make a turn in `lay`.
pub fn measure(strands: usize, diameter: f64, lay: f64) -> Result<Measured> {
    if !(3..=8).contains(&strands) {
        return Err(Error::range(format!(
            "a laid rope has three to eight strands, not {strands}"
        )));
    }
    positive("a rope diameter", diameter)?;
    positive("a lay length", lay)?;
    if lay < diameter {
        return Err(Error::range(
            "a lay shorter than the rope is wide is not a laid rope; measure over several lays",
        ));
    }
    let cot = 1.0 / (PI / strands as f64).tan();
    let round = diameter / CLOSING;
    let mut angle = 30f64.to_radians();
    for _ in 0..200 {
        let strand = round / (1.0 + (1.0 + (cot / angle.cos()).powi(2)).sqrt());
        let radius = (round - strand) / 2.0 * CLOSING;
        let next = (TAU * radius / lay).atan();
        if (next - angle).abs() < 1e-14 {
            return Ok(Measured {
                strands,
                diameter,
                lay,
                angle: next,
                strand,
                radius,
            });
        }
        angle = next;
    }
    Err(Error::NoConvergence {
        what: "the lay angle of a measured rope",
        iterations: 200,
    })
}

/// The lay length from a count of lays over a measured length.
pub fn lay_from_count(lays: f64, over: f64) -> Result<f64> {
    positive("a count of lays", lays)?;
    positive("the length measured over", over)?;
    Ok(over / lays)
}
