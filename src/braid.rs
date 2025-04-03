//! Braided and plaited rope, for comparison with laid: made on a braiding machine rather than
//! a walk, from strands that pass over and under each other.
//!
//! Half the strands run each way round, so a braid has no torque and does not kink, which is
//! why plaited eight strand took over from laid rope for mooring. A braid is described by its
//! strands (carriers on the machine) and its braid angle, the angle each strand makes with the
//! rope's axis; a pick is one crossing of strands along the rope, and the picks a metre follow
//! from the angle and the diameter.

use std::f64::consts::PI;

use crate::error::{positive, Error, Result};
use crate::fibre::Fibre;
use crate::yarn::default_packing;

/// How a braid's strands cross, by how many strands there are.
pub fn pattern(strands: usize) -> Result<&'static str> {
    match strands {
        8 => Ok("eight strand plait: four S and four Z strands, in pairs"),
        12 => Ok("twelve strand braid: six each way, single strands over two and under two"),
        16 => Ok("sixteen strand braid: eight each way, a round braid for sheaths and halyards"),
        _ => Err(Error::range(format!(
            "braids here have 8, 12 or 16 strands, not {strands}"
        ))),
    }
}

/// The share of a braid's circle that is fibre: the strands flatten against one another as
/// they cross and leave less gap than a laid rope.
pub const BRAID_FILL: f64 = 0.62;

/// A braided rope.
#[derive(Debug, Clone, PartialEq)]
pub struct Braid {
    pub fibre: &'static Fibre,
    pub strands: usize,
    /// Diameter, m.
    pub diameter: f64,
    /// Angle of each strand to the axis, radians.
    pub angle: f64,
}

impl Braid {
    /// A braid of a fibre, strand count, diameter and braid angle.
    pub fn new(fibre: &'static Fibre, strands: usize, diameter: f64, angle: f64) -> Result<Braid> {
        pattern(strands)?;
        positive("a braid diameter", diameter)?;
        if !(angle > 5f64.to_radians() && angle < 45f64.to_radians()) {
            return Err(Error::range(format!(
                "a braid angle must lie between 5 and 45 degrees, not {:.1}",
                angle.to_degrees()
            )));
        }
        Ok(Braid {
            fibre,
            strands,
            diameter,
            angle,
        })
    }

    /// Strand length for each metre of braid.
    pub fn take_up(&self) -> f64 {
        1.0 / self.angle.cos()
    }

    /// Length along the braid of one turn of a strand, m: the braid's lay.
    pub fn lay(&self) -> f64 {
        PI * self.diameter / self.angle.tan()
    }

    /// Crossings of strands a metre: each strand meets every strand running the other way
    /// once a turn, half the strands running each way.
    pub fn picks_per_metre(&self) -> f64 {
        self.strands as f64 / 2.0 / self.lay()
    }

    /// Weight, kg/m.
    pub fn mass(&self) -> f64 {
        PI / 4.0
            * self.diameter.powi(2)
            * self.fibre.density
            * BRAID_FILL
            * default_packing(self.fibre)
            / default_packing(self.fibre).max(0.75)
    }

    /// The count of each strand, tex.
    pub fn strand_tex(&self) -> f64 {
        self.mass() / self.take_up() / self.strands as f64 * 1e6
    }

    /// The share of the strands' strength the braid keeps: the squared cosine of the braid
    /// angle, and nine tenths for the crossings, which nip the strands.
    pub fn efficiency(&self) -> f64 {
        self.angle.cos().powi(2) * 0.9
    }

    /// Breaking force from strands of a tenacity in N/tex, N.
    pub fn breaking_force(&self, strand_tenacity: f64) -> f64 {
        self.strand_tex() * self.strands as f64 * strand_tenacity * self.efficiency()
    }
}
