//! Setting up a rope for an order: how many yarns of what count, laid how hard, to come out
//! at the size the customer asked for.
//!
//! A rope's size goes as the square root of the yarn in it, so the yarns a strand needs grow
//! with the square of the size. Yarns come in whole numbers, so the rope comes out a little
//! over or under; the design says by how much.

use crate::construction::{Construction, Kind};
use crate::error::{positive, Error, Result};
use crate::fibre::Fibre;
use crate::rope::{Angles, Geometry, Rope};
use crate::yarn::Yarn;

/// How hard a rope is laid: how steeply its strands and yarns are twisted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hardness {
    Soft,
    Medium,
    Hard,
}

impl Hardness {
    /// Every hardness, softest first.
    pub const ALL: [Hardness; 3] = [Hardness::Soft, Hardness::Medium, Hardness::Hard];

    /// Read a hardness; "plain" and "standard" are the trade's words for medium.
    pub fn parse(text: &str) -> Result<Hardness> {
        match text.trim().to_ascii_lowercase().as_str() {
            "soft" | "soft laid" => Ok(Hardness::Soft),
            "medium" | "plain" | "standard" | "ordinary" => Ok(Hardness::Medium),
            "hard" | "hard laid" | "firm" => Ok(Hardness::Hard),
            _ => Err(Error::Parse {
                what: "a hardness of lay (soft, medium or hard)",
                text: text.to_string(),
            }),
        }
    }

    /// The name.
    pub fn name(self) -> &'static str {
        match self {
            Hardness::Soft => "soft",
            Hardness::Medium => "medium",
            Hardness::Hard => "hard",
        }
    }

    /// The angle the strands lie at in the rope, in degrees.
    pub fn lay_degrees(self) -> f64 {
        match self {
            Hardness::Soft => 28.0,
            Hardness::Medium => 32.0,
            Hardness::Hard => 37.0,
        }
    }

    /// The angle the outer yarns lie at in a strand, in degrees: a little flatter than the
    /// lay, so the yarns on the outside of the finished rope run nearly along it.
    pub fn strand_degrees(self) -> f64 {
        self.lay_degrees() - 2.0
    }

    /// What the hardness is for.
    pub fn note(self) -> &'static str {
        match self {
            Hardness::Soft => "pliable and strong for its size, but opens up and wears",
            Hardness::Medium => "the ordinary lay, a balance of strength and wear",
            Hardness::Hard => "firm and slow to take water or grit, but stiff and weaker",
        }
    }
}

/// The yarn count a rope of a diameter in metres is usually spun from, in tex: coarser yarn
/// for bigger rope, from 600 tex for a line to 8 ktex for a hawser of a hand's width.
pub fn usual_yarn_tex(diameter: f64) -> f64 {
    (150.0 * diameter * 1e3).clamp(600.0, 8000.0)
}

/// The surface angle a rope yarn is spun to, in radians: the angle that makes a staple yarn
/// strongest, or a light eight degrees to hold a filament yarn together.
pub fn usual_yarn_angle(fibre: &'static Fibre, tex: f64) -> Result<f64> {
    let y = Yarn::new(fibre, tex, 0.0)?;
    if fibre.is_staple() {
        let best = y.with_twist(y.optimum_twist())?;
        Ok(best.surface_angle())
    } else {
        Ok(8f64.to_radians())
    }
}

/// What a customer orders.
#[derive(Debug, Clone, PartialEq)]
pub struct Spec {
    pub construction: Construction,
    pub fibre: &'static Fibre,
    /// The finished diameter wanted, m.
    pub diameter: f64,
    pub hardness: Hardness,
    /// The yarn count to spin, tex; the usual count for the size when not given.
    pub yarn_tex: Option<f64>,
    /// A lay angle in radians, in place of the hardness's.
    pub lay_angle: Option<f64>,
    /// A strand angle in radians, in place of the hardness's.
    pub strand_angle: Option<f64>,
}

impl Spec {
    /// An order for a construction of a fibre at a size, medium laid of the usual yarn.
    pub fn new(kind: Kind, fibre: &'static Fibre, diameter: f64) -> Result<Spec> {
        positive("a rope diameter", diameter)?;
        if diameter > 0.25 {
            return Err(Error::range(format!(
                "a rope of {:.0} mm is beyond any ropewalk; lay it as a cable",
                diameter * 1e3
            )));
        }
        Ok(Spec {
            construction: Construction::usual(kind),
            fibre,
            diameter,
            hardness: Hardness::Medium,
            yarn_tex: None,
            lay_angle: None,
            strand_angle: None,
        })
    }

    /// The yarn count to spin: the order's own, or the usual count for the size of the
    /// three strand rope it is built of, which for a cable is a hawser of half its size.
    pub fn tex(&self) -> f64 {
        let size = if self.construction.kind == Kind::Cable {
            self.diameter / 2.0
        } else {
            self.diameter
        };
        self.yarn_tex.unwrap_or_else(|| usual_yarn_tex(size))
    }

    /// The angles the hardness sets.
    pub fn angles(&self, yarn_tex: f64) -> Result<Angles> {
        let lay = self
            .lay_angle
            .unwrap_or_else(|| self.hardness.lay_degrees().to_radians());
        let strand = self.strand_angle.unwrap_or_else(|| {
            lay - (self.hardness.lay_degrees() - self.hardness.strand_degrees()).to_radians()
        });
        for (what, a) in [("lay", lay), ("strand", strand)] {
            if !(a.is_finite() && (10f64.to_radians()..=55f64.to_radians()).contains(&a)) {
                return Err(Error::range(format!(
                    "a {what} angle of {:.1} degrees is outside the 10 to 55 a walk can lay",
                    a.to_degrees()
                )));
            }
        }
        Ok(Angles {
            yarn: usual_yarn_angle(self.fibre, yarn_tex)?,
            strand,
            lay,
            cable: lay - 4f64.to_radians(),
        })
    }
}

/// A design: the rope as it will be set up, and how near the order it comes.
#[derive(Debug, Clone, PartialEq)]
pub struct Design {
    pub rope: Rope,
    pub geometry: Geometry,
    /// The diameter ordered, m.
    pub wanted: f64,
}

impl Design {
    /// How far over (positive) or under the ordered size the rope comes, as a fraction.
    pub fn error(&self) -> f64 {
        self.geometry.diameter / self.wanted - 1.0
    }
}

/// The yarns a strand needs for an order, before rounding to a whole yarn.
pub fn yarns_exact(spec: &Spec) -> Result<f64> {
    let tex = spec.tex();
    positive("a yarn count", tex)?;
    let probe = Rope::new(spec.construction, spec.fibre, tex, 100, spec.angles(tex)?)?;
    let g = probe.geometry()?;
    Ok(100.0 * (spec.diameter / g.diameter).powi(2))
}

/// Design the rope for an order: the yarns a strand needs, rounded to the nearest whole yarn.
pub fn design(spec: &Spec) -> Result<Design> {
    let tex = spec.tex();
    let exact = yarns_exact(spec)?;
    let yarns = exact.round().max(1.0) as usize;
    let rope = Rope::new(spec.construction, spec.fibre, tex, yarns, spec.angles(tex)?)?;
    let geometry = rope.geometry()?;
    Ok(Design {
        rope,
        geometry,
        wanted: spec.diameter,
    })
}

/// The yarn count that makes an order come out exactly with a given number of yarns in each
/// strand, in tex: the way to hit a size when the plate is already drilled.
pub fn yarn_tex_for(spec: &Spec, yarns: usize) -> Result<f64> {
    if yarns == 0 {
        return Err(Error::range("a strand needs at least one yarn"));
    }
    let tex = spec.tex();
    let exact = yarns_exact(spec)?;
    let first = tex * exact / yarns as f64;
    // the yarn angle moves a little with the count, so settle it again at the new count
    let again = Spec {
        yarn_tex: Some(first),
        ..spec.clone()
    };
    Ok(first * yarns_exact(&again)? / yarns as f64)
}
