//! Grommets: endless rings laid up from a single strand, for strops, beckets and quoits.
//!
//! One strand is unlaid from a length of the rope and laid back round itself in the lay it
//! came from, three times round, so the ring has three strands at every point like the rope
//! it came from. The two ends meet, are halved and tucked away, and the ring is as strong as
//! two parts of the rope, less what the tucked join costs.

use std::f64::consts::PI;

use crate::error::{positive, Error, Result};
use crate::rope::Geometry;

/// Rope diameters of strand left at each end to halve and tuck.
pub const TAILS: f64 = 6.0;
/// The share of two parts of rope a grommet keeps, the join tucked away.
pub const EFFICIENCY: f64 = 0.85;

/// What a grommet takes.
#[derive(Debug, Clone, PartialEq)]
pub struct Grommet {
    /// Inside diameter of the ring, m.
    pub inside: f64,
    /// Length round the ring along the centre of its rope, m.
    pub round: f64,
    /// Strand the ring is laid from, tails included, m.
    pub strand: f64,
    /// Rope to cut to unlay that strand from, m.
    pub rope: f64,
}

impl Grommet {
    /// The breaking force of the ring from the rope's own, N: two parts, less the join.
    pub fn breaking_force(&self, rope_breaking: f64) -> f64 {
        2.0 * rope_breaking * EFFICIENCY
    }
}

/// A grommet of an inside diameter from a rope's geometry.
pub fn grommet(g: &Geometry, inside: f64) -> Result<Grommet> {
    positive("a grommet's inside diameter", inside)?;
    if g.cable.is_some() {
        return Err(Error::spec(
            "a grommet is laid from a hawser's strand, not a cable's",
        ));
    }
    if inside < 3.0 * g.diameter {
        return Err(Error::range(
            "a grommet less than three rope diameters inside will not lay up fair",
        ));
    }
    let round = PI * (inside + g.diameter);
    // three times round, each turn taking up its lay as the rope itself does
    let strand = 3.0 * round * g.lay_take_up + 2.0 * TAILS * g.diameter;
    Ok(Grommet {
        inside,
        round,
        strand,
        rope: strand / g.lay_take_up,
    })
}
