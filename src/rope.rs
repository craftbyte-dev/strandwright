//! A laid rope from its yarn up: the size, lay and weight that follow from what goes in.
//!
//! A rope is described the way a ropemaker sets up the walk: the fibre, the yarn count, the
//! yarns in each strand and three angles. The yarn angle is the twist the spinner put in, the
//! strand angle the fore-turn the forming hooks put into each strand (the angle its outer yarns
//! lie at), and the lay angle the angle the strands lie at in the rope. A cable laid rope has a
//! fourth, the angle its hawsers lie at in the cable.

use std::f64::consts::{PI, TAU};

use crate::construction::{Construction, Kind};
use crate::error::{positive, Error, Result};
use crate::fibre::Fibre;
use crate::packing::{self, CLOSING};
use crate::yarn::{self, Yarn};

/// The angles a rope is made at, in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Angles {
    /// Surface angle of the fibres in a yarn.
    pub yarn: f64,
    /// Surface angle of the yarns in a strand.
    pub strand: f64,
    /// Angle of the strands in the rope, at the strands' centres.
    pub lay: f64,
    /// Angle of the hawsers in a cable, at their centres; unused by other constructions.
    pub cable: f64,
}

impl Angles {
    /// Angles given in degrees.
    pub fn degrees(yarn: f64, strand: f64, lay: f64, cable: f64) -> Angles {
        Angles {
            yarn: yarn.to_radians(),
            strand: strand.to_radians(),
            lay: lay.to_radians(),
            cable: cable.to_radians(),
        }
    }
}

/// A laid rope as it is set up on the walk.
#[derive(Debug, Clone, PartialEq)]
pub struct Rope {
    pub construction: Construction,
    pub fibre: &'static Fibre,
    /// Count of each yarn, as spun, in tex.
    pub yarn_tex: f64,
    /// Yarns in each strand.
    pub yarns: usize,
    pub angles: Angles,
    /// Share of each yarn's section that is fibre.
    pub packing: f64,
}

/// The geometry of a cable's outer stage.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CableStage {
    /// Radius the hawsers' centres wind at, m.
    pub radius: f64,
    /// Length of one turn of a hawser, m.
    pub lay: f64,
    /// Hawser length for each metre of cable.
    pub take_up: f64,
    /// The cable's diameter, m.
    pub diameter: f64,
}

/// Everything about a rope's shape and weight.
#[derive(Debug, Clone, PartialEq)]
pub struct Geometry {
    pub yarn_diameter: f64,
    /// Twist of each yarn, turns a metre of yarn.
    pub yarn_twist: f64,
    /// Fibre length for each metre of yarn.
    pub yarn_take_up: f64,
    pub strand_diameter: f64,
    /// Twist of each strand, turns a metre of strand.
    pub strand_twist: f64,
    /// Yarn length for each metre of strand.
    pub strand_take_up: f64,
    /// Count of one strand, tex.
    pub strand_tex: f64,
    /// Radius the strands' centres wind at, m.
    pub lay_radius: f64,
    /// Length of one turn of a strand along the rope, m.
    pub lay_length: f64,
    /// Strand length for each metre of rope.
    pub lay_take_up: f64,
    /// Diameter of the three or four strand rope, m: a hawser's when the rope is a cable.
    pub rope_diameter: f64,
    /// Diameter of the heart a shroud laid rope is laid round, m; none otherwise.
    pub heart: Option<f64>,
    pub cable: Option<CableStage>,
    /// The finished rope's diameter, m.
    pub diameter: f64,
    /// Mass a metre of finished rope, kg/m.
    pub mass: f64,
}

impl Geometry {
    /// Yarn length in each metre of finished rope, for every yarn together.
    pub fn yarn_per_metre(&self, strands: usize, yarns: usize) -> f64 {
        let cable = self.cable.map_or(1.0, |c| 3.0 * c.take_up);
        strands as f64 * yarns as f64 * self.strand_take_up * self.lay_take_up * cable
    }

    /// Length of a strand for each metre of finished rope.
    pub fn strand_per_metre(&self) -> f64 {
        self.lay_take_up * self.cable.map_or(1.0, |c| c.take_up)
    }

    /// The rope's girth, pi times its diameter, m.
    pub fn girth(&self) -> f64 {
        PI * self.diameter
    }

    /// The lay length as a multiple of the diameter, which is how the trade judges it.
    pub fn lay_ratio(&self) -> f64 {
        self.cable.map_or(self.lay_length, |c| c.lay) / self.diameter
    }
}

fn check_angle(what: &str, a: f64) -> Result<()> {
    if a.is_finite() && a > 0.0 && a < 60f64.to_radians() {
        Ok(())
    } else {
        Err(Error::range(format!(
            "the {what} angle must lie between 0 and 60 degrees, not {:.1}",
            a.to_degrees()
        )))
    }
}

impl Rope {
    /// A rope of a construction, fibre, yarn count, yarns in a strand and angles, the yarns
    /// packed as the trade usually packs them.
    pub fn new(
        construction: Construction,
        fibre: &'static Fibre,
        yarn_tex: f64,
        yarns: usize,
        angles: Angles,
    ) -> Result<Rope> {
        positive("a yarn count", yarn_tex)?;
        if yarns == 0 {
            return Err(Error::range("a strand needs at least one yarn"));
        }
        if yarns > 2000 {
            return Err(Error::range(format!(
                "{yarns} yarns is more than any register plate takes"
            )));
        }
        check_angle("yarn", angles.yarn)?;
        check_angle("strand", angles.strand)?;
        check_angle("lay", angles.lay)?;
        if construction.kind == Kind::Cable {
            check_angle("cable", angles.cable)?;
        }
        Ok(Rope {
            construction,
            fibre,
            yarn_tex,
            yarns,
            angles,
            packing: yarn::default_packing(fibre),
        })
    }

    /// The yarn as spun.
    pub fn yarn(&self) -> Yarn {
        let d = yarn::diameter(self.yarn_tex, self.fibre.density, self.packing);
        let mut y = Yarn::new(
            self.fibre,
            self.yarn_tex,
            yarn::twist_for_angle(self.angles.yarn, d),
        )
        .expect("a checked rope has a good yarn");
        y.packing = self.packing;
        y.hand = self.construction.yarn_hand();
        y
    }

    /// The rope's shape and weight.
    pub fn geometry(&self) -> Result<Geometry> {
        let y = self.yarn();
        let strands = self.construction.kind.strands();
        let strand_take_up = yarn::retraction(self.angles.strand);
        let mean = (1.0 / strand_take_up).acos();
        let raw_tex = self.yarns as f64 * self.yarn_tex;
        let strand_diameter =
            packing::strand_diameter(raw_tex, self.fibre.density, self.packing, mean)?;
        let strand_twist = yarn::twist_for_angle(self.angles.strand, strand_diameter);
        let strand_tex = raw_tex * strand_take_up;
        let round = packing::rope_diameter(strands, strand_diameter, self.angles.lay)?;
        let lay_radius = (round - strand_diameter) / 2.0 * CLOSING;
        let lay_length = TAU * lay_radius / self.angles.lay.tan();
        let lay_take_up = 1.0 / self.angles.lay.cos();
        let rope_diameter = round * CLOSING;
        let heart = if self.construction.kind.has_heart() {
            Some(packing::heart_diameter(strands, strand_diameter, self.angles.lay)? * CLOSING)
        } else {
            None
        };
        let mut mass = strands as f64 * strand_tex * lay_take_up * 1e-6;
        if let Some(h) = heart {
            mass += PI / 4.0 * h * h * self.fibre.density * self.packing * 0.5;
        }
        let (cable, diameter) = if self.construction.kind == Kind::Cable {
            let a = self.angles.cable;
            let round = packing::rope_diameter(3, rope_diameter, a)?;
            let radius = (round - rope_diameter) / 2.0 * CLOSING;
            let take_up = 1.0 / a.cos();
            mass *= 3.0 * take_up;
            let diameter = round * CLOSING;
            let stage = CableStage {
                radius,
                lay: TAU * radius / a.tan(),
                take_up,
                diameter,
            };
            (Some(stage), diameter)
        } else {
            (None, rope_diameter)
        };
        Ok(Geometry {
            yarn_diameter: y.diameter(),
            yarn_twist: y.twist,
            yarn_take_up: y.retraction(),
            strand_diameter,
            strand_twist,
            strand_take_up,
            strand_tex,
            lay_radius,
            lay_length,
            lay_take_up,
            rope_diameter,
            heart,
            cable,
            diameter,
            mass,
        })
    }
}
