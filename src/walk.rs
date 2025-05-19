//! The ropewalk: how long a rope a walk makes, and the yarn and fibre that go into it.
//!
//! The yarns are drawn out the full length of the walk. Twisting them into strands shortens
//! them by the strand's take up, and laying the strands into rope shortens them again by the
//! lay's. A little is lost at each end, round the hooks at the head and at the sledge, and is
//! cut off when the rope is finished. So a walk of a thousand feet made a rope of about 120
//! fathoms, which is how the standard coil got its length.

use crate::error::{not_negative, positive, Error, Result};
use crate::rope::{Geometry, Rope};

/// What the fibre loses before it is yarn: hackling and carding throw out short fibre and
/// dirt from a natural fibre, a filament loses only its ends.
pub fn spinning_waste(rope: &Rope) -> f64 {
    if rope.fibre.is_staple() {
        0.10
    } else {
        0.02
    }
}

/// The longest walk the crate accepts, m: five times the longest ever built.
pub const LONGEST: f64 = 2000.0;

/// A ropewalk.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Walk {
    /// Length from the forming hooks at the head to the sledge at its furthest, m.
    pub length: f64,
    /// Yarn lost at each end, round the hooks and in the whipping, m.
    pub end_waste: f64,
}

impl Walk {
    /// A walk of a length that loses a fathom at each end.
    pub fn new(length: f64) -> Result<Walk> {
        positive("a walk length", length)?;
        Walk::with_waste(length, crate::units::FATHOM)
    }

    /// A walk of a length that loses a length at each end.
    pub fn with_waste(length: f64, end_waste: f64) -> Result<Walk> {
        positive("a walk length", length)?;
        not_negative("the waste at each end", end_waste)?;
        if length > LONGEST {
            return Err(Error::range(format!(
                "a walk of {length:.0} m is longer than any ropewalk ever built; the longest ran about 400 m"
            )));
        }
        if 2.0 * end_waste >= length {
            return Err(Error::range("the waste at the ends takes the whole walk"));
        }
        Ok(Walk { length, end_waste })
    }
}

/// Yarn length for each metre of finished rope, along one yarn's path: the strand take up
/// times the lay take up, times the cable's for a cable.
pub fn contraction(g: &Geometry) -> f64 {
    g.strand_take_up * g.strand_per_metre()
}

/// The finished length a walk makes of a rope, after the ends are cut off, m.
pub fn rope_from_walk(walk: &Walk, g: &Geometry) -> f64 {
    (walk.length - 2.0 * walk.end_waste) / contraction(g)
}

/// The walk a finished length of rope needs, m.
pub fn walk_for_rope(length: f64, end_waste: f64, g: &Geometry) -> Result<f64> {
    positive("a rope length", length)?;
    not_negative("the waste at each end", end_waste)?;
    Ok(length * contraction(g) + 2.0 * end_waste)
}

/// What a length of rope takes to make.
#[derive(Debug, Clone, PartialEq)]
pub struct Bill {
    /// Finished rope, m.
    pub rope: f64,
    /// Walk the yarns are drawn out to, m.
    pub walk: f64,
    /// Yarns drawn out, each the walk's length.
    pub yarns: usize,
    /// Every yarn together, m.
    pub yarn_length: f64,
    /// Yarn by weight, kg.
    pub yarn_mass: f64,
    /// Fibre to buy, spinning waste included, kg.
    pub fibre_mass: f64,
    /// The finished rope's weight, kg.
    pub rope_mass: f64,
}

/// The yarn and fibre a length of a rope needs, drawn out on a walk with a waste at each end.
pub fn bill(rope: &Rope, length: f64, end_waste: f64) -> Result<Bill> {
    let g = rope.geometry()?;
    let walk = walk_for_rope(length, end_waste, &g)?;
    let strands = rope.construction.kind.strands();
    let hawsers = if g.cable.is_some() { 3 } else { 1 };
    let yarns = strands * hawsers * rope.yarns;
    let yarn_length = yarns as f64 * walk;
    let yarn_mass = yarn_length * rope.yarn_tex * 1e-6;
    Ok(Bill {
        rope: length,
        walk,
        yarns,
        yarn_length,
        yarn_mass,
        fibre_mass: yarn_mass / (1.0 - spinning_waste(rope)),
        rope_mass: g.mass * length,
    })
}

impl Bill {
    /// The share of the yarn that ends up as rope rather than waste at the ends.
    pub fn yield_share(&self) -> f64 {
        self.rope_mass / self.yarn_mass
    }
}
