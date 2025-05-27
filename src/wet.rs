//! What water does to a laid rope: natural fibre swells, the rope thickens and draws up short.
//!
//! A wet fibre swells across but hardly at all along its length. The yarns' lengths and the
//! turns of twist in each stage stay as they were, so when the strands swell each helix has
//! to wind round a bigger radius with the same length of yarn in each turn, and the turn gets
//! shorter: the rope shortens and its lay grows steeper. A wet manila rope set up taut
//! between two posts can pull them over, and a flagpole halyard left taut in the rain breaks.

use std::f64::consts::TAU;

use crate::error::{Error, Result};
use crate::fibre::Fibre;
use crate::rope::{Geometry, Rope};

/// How much a fibre swells across when soaked, as a share of its diameter.
pub fn swell(fibre: &Fibre) -> f64 {
    match fibre.name {
        "cotton" | "hemp" | "flax" | "jute" => 0.20,
        "manila" | "sisal" => 0.15,
        "coir" => 0.10,
        "nylon" => 0.03,
        _ => 0.0,
    }
}

/// A helix of a radius and lay keeping its turn length while its radius grows by a share:
/// the new lay length, or none when the yarn is too short to go round at all.
fn swollen_lay(radius: f64, lay: f64, grow: f64) -> Option<f64> {
    let turn = (lay * lay + (TAU * radius).powi(2)).sqrt();
    let round = TAU * radius * (1.0 + grow);
    (turn > round).then(|| (turn * turn - round * round).sqrt())
}

/// A rope soaked through.
#[derive(Debug, Clone, PartialEq)]
pub struct Soaked {
    /// The share of its length the rope loses.
    pub shrink: f64,
    /// Its diameter wet, m.
    pub diameter: f64,
    /// Its lay angle wet, radians.
    pub lay_angle: f64,
}

/// What soaking does to a rope.
pub fn soak(rope: &Rope, g: &Geometry) -> Result<Soaked> {
    let s = swell(rope.fibre);
    // the strand: yarns at the outside wind round a radius grown by the swell
    let strand_radius = g.strand_diameter / 2.0;
    let strand_lay = 1.0 / g.strand_twist;
    let strand_wet = swollen_lay(strand_radius, strand_lay, s)
        .ok_or_else(|| Error::range("the strands would lock solid wet"))?;
    let strand_short = strand_wet / strand_lay;
    // the rope: strands wind round the lay radius, itself grown, from strands that are shorter
    let rope_wet = swollen_lay(g.lay_radius, g.lay_length * strand_short, s)
        .ok_or_else(|| Error::range("the rope would lock solid wet"))?;
    let shrink = 1.0 - rope_wet / g.lay_length;
    let lay_angle = (TAU * g.lay_radius * (1.0 + s) / rope_wet).atan();
    Ok(Soaked {
        shrink,
        diameter: g.diameter * (1.0 + s),
        lay_angle,
    })
}
