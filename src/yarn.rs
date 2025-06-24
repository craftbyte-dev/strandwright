//! Rope yarn: fibres drawn into a sliver and twisted so they grip one another.
//!
//! A yarn is described by its fibre, its count in tex and its twist in turns a metre. Its
//! diameter follows from the count, the fibre density and how closely the fibres pack; the
//! angle the surface fibres lie at follows from the diameter and the twist. Every fibre in an
//! ideal twisted yarn lies on a helix whose angle grows from nothing at the centre to the
//! surface angle at the rim, and the sums below average over that cross section.

use crate::error::{positive, Error, Result};
use crate::fibre::Fibre;

/// How closely fibres pack in a yarn when the trade gives no figure: the share of the yarn's
/// section that is fibre. A hard twisted rope yarn sits near 0.7, a filament yarn near 0.8;
/// with these a finished rope weighs what the cordage tables say it should.
pub fn default_packing(fibre: &Fibre) -> f64 {
    if fibre.is_staple() {
        0.7
    } else {
        0.8
    }
}

/// The way a twist runs: Z when the fibres slope like the middle of a Z as the yarn hangs,
/// S like the middle of an S. Each stage of a laid rope is twisted against the one before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hand {
    Z,
    S,
}

impl Hand {
    /// The other hand.
    pub fn opposite(self) -> Hand {
        match self {
            Hand::Z => Hand::S,
            Hand::S => Hand::Z,
        }
    }

    /// Read "Z" or "S", or "right" and "left" as a ropemaker says them of a laid rope.
    pub fn parse(text: &str) -> Result<Hand> {
        match text.trim().to_ascii_lowercase().as_str() {
            "z" | "right" | "right hand" => Ok(Hand::Z),
            "s" | "left" | "left hand" => Ok(Hand::S),
            _ => Err(Error::Parse {
                what: "a hand of twist (Z or S)",
                text: text.to_string(),
            }),
        }
    }

    /// The letter.
    pub fn letter(self) -> &'static str {
        match self {
            Hand::Z => "Z",
            Hand::S => "S",
        }
    }
}

/// A yarn.
#[derive(Debug, Clone, PartialEq)]
pub struct Yarn {
    pub fibre: &'static Fibre,
    /// Count in tex, grams a kilometre.
    pub tex: f64,
    /// Twist in turns a metre of yarn.
    pub twist: f64,
    /// Share of the section that is fibre.
    pub packing: f64,
    pub hand: Hand,
}

impl Yarn {
    /// A yarn of a fibre at a count and twist, Z twisted, packed as the trade usually packs it.
    pub fn new(fibre: &'static Fibre, tex: f64, twist: f64) -> Result<Yarn> {
        positive("a yarn count", tex)?;
        if !twist.is_finite() || twist < 0.0 {
            return Err(Error::range(format!(
                "a twist cannot be negative, not {twist}"
            )));
        }
        Ok(Yarn {
            fibre,
            tex,
            twist,
            packing: default_packing(fibre),
            hand: Hand::Z,
        })
    }

    /// The same yarn packed to a given share of fibre.
    pub fn packed(mut self, packing: f64) -> Result<Yarn> {
        if !(packing > 0.1 && packing <= 0.9069) {
            return Err(Error::range(format!(
                "a packing of {packing} is outside 0.1 to 0.907, the closest round fibres pack"
            )));
        }
        self.packing = packing;
        Ok(self)
    }

    /// The diameter in metres.
    pub fn diameter(&self) -> f64 {
        diameter(self.tex, self.fibre.density, self.packing)
    }

    /// The angle the surface fibres make with the yarn's axis, in radians.
    pub fn surface_angle(&self) -> f64 {
        (std::f64::consts::PI * self.diameter() * self.twist).atan()
    }

    /// The tex twist factor, turns a metre times the square root of the count: yarns of one
    /// fibre with the same factor have the same surface angle whatever their count.
    pub fn twist_factor(&self) -> f64 {
        self.twist * self.tex.sqrt()
    }

    /// The mean of the squared cosine of the fibre angle over the section: the share of
    /// fibre strength that pulls along the yarn.
    pub fn obliquity(&self) -> f64 {
        mean_cos_squared(self.surface_angle())
    }

    /// Fibre length to yarn length: the twist takes up this much more fibre than yarn.
    pub fn retraction(&self) -> f64 {
        retraction(self.surface_angle())
    }

    /// The surface angle below which staple fibres slip past one another rather than break,
    /// in radians: its tangent is three times the square root of diameter over staple
    /// length, so long fibres in a fine yarn need little twist. A filament cannot slip.
    pub fn critical_angle(&self) -> f64 {
        match self.fibre.staple {
            Some(length) => (3.0 * (self.diameter() / length).sqrt()).atan(),
            None => 0.0,
        }
    }

    /// The share of the fibres held by twist rather than slipping: nothing for an untwisted
    /// staple yarn, rising smoothly to all of them well past the critical angle.
    pub fn grip(&self) -> f64 {
        let critical = self.critical_angle();
        if critical == 0.0 {
            return 1.0;
        }
        let r = self.surface_angle().tan() / critical.tan();
        1.0 - (-r * r).exp()
    }

    /// Yarn strength as a share of the fibres' strength: the bundle share, times the grip,
    /// times the obliquity.
    pub fn efficiency(&self) -> f64 {
        bundle_efficiency(self.fibre) * self.grip() * self.obliquity()
    }

    /// The yarn's tenacity, N/tex.
    pub fn tenacity(&self) -> f64 {
        self.fibre.tenacity * self.efficiency()
    }

    /// The force that breaks the yarn, N.
    pub fn breaking_force(&self) -> f64 {
        self.tenacity() * self.tex
    }

    /// The twist in turns a metre that makes this yarn strongest, searched up to a surface
    /// angle of 45 degrees. A filament yarn is strongest untwisted.
    pub fn optimum_twist(&self) -> f64 {
        if self.critical_angle() == 0.0 {
            return 0.0;
        }
        let top = twist_for_angle(std::f64::consts::FRAC_PI_4, self.diameter());
        let mut probe = self.clone();
        crate::numeric::maximise(
            |t| {
                probe.twist = t;
                probe.efficiency()
            },
            0.0,
            top,
            90,
        )
    }

    /// The same yarn at another twist.
    pub fn with_twist(&self, twist: f64) -> Result<Yarn> {
        let mut y = Yarn::new(self.fibre, self.tex, twist)?;
        y.packing = self.packing;
        y.hand = self.hand;
        Ok(y)
    }
}

/// The share of the single fibre strength a parallel bundle of them gives: the weakest
/// fibres break first and throw their load on the rest. Natural fibres vary more.
pub fn bundle_efficiency(fibre: &Fibre) -> f64 {
    if fibre.is_staple() {
        0.7
    } else {
        0.9
    }
}

/// The diameter of a bundle of a count in tex, of fibre of a density in kg/m3, packed to a
/// share of fibre.
pub fn diameter(tex: f64, density: f64, packing: f64) -> f64 {
    (4.0 * tex * 1e-6 / (std::f64::consts::PI * density * packing)).sqrt()
}

/// The twist in turns a metre that gives a surface angle in radians on a diameter in metres.
pub fn twist_for_angle(angle: f64, diameter: f64) -> f64 {
    angle.tan() / (std::f64::consts::PI * diameter)
}

/// The twist in turns a metre for a tex twist factor and a count.
pub fn twist_for_factor(factor: f64, tex: f64) -> f64 {
    factor / tex.sqrt()
}

/// The mean of cos squared over the section of an ideal helix with a surface angle in
/// radians: ln(1 + tan2) / tan2, which falls from 1 for no twist.
pub fn mean_cos_squared(angle: f64) -> f64 {
    let u = angle.tan().powi(2);
    if u < 1e-9 {
        1.0 - u / 2.0
    } else {
        u.ln_1p() / u
    }
}

/// Fibre length over yarn length for an ideal helix: (1 + sec) / 2 of the surface angle.
pub fn retraction(angle: f64) -> f64 {
    (1.0 + 1.0 / angle.cos()) / 2.0
}

/// The cotton twist multiplier, turns an inch over the square root of the English count,
/// as a tex twist factor.
pub fn factor_from_multiplier(multiplier: f64) -> f64 {
    let tex_per_ne = 1e6 * crate::units::POUND / (840.0 * crate::units::YARD);
    multiplier / crate::units::INCH * tex_per_ne.sqrt()
}

/// The share of its mean strength a yarn of an uneven count keeps: a yarn breaks at its thin
/// places, and over a gauge length the thinnest place is about two standard deviations below
/// the mean count, losing that share of its fibre. `cv` is the count's coefficient of
/// variation; a hand spun rope yarn runs 8 to 15 per cent, a frame spun one 4 to 8.
pub fn evenness_factor(cv: f64) -> crate::error::Result<f64> {
    if !(cv.is_finite() && (0.0..0.4).contains(&cv)) {
        return Err(Error::range(format!(
            "a count varying by {:.0} per cent is not a yarn",
            cv * 100.0
        )));
    }
    Ok(1.0 - 2.0 * cv)
}

/// The tex of the thinnest place in a yarn of a mean count and coefficient of variation.
pub fn thinnest(tex: f64, cv: f64) -> crate::error::Result<f64> {
    Ok(tex * evenness_factor(cv)?)
}
