//! What a rope will hold: its breaking force built up from its yarns, and the guide figures
//! the trade's tables give for a size.
//!
//! A rope is weaker than its yarns put together. Each stage of twist lays the yarns at an
//! angle to the pull, so only part of each yarn's strength pulls along the rope: the strand
//! loses the mean squared cosine of its yarns' angles, the lay the squared cosine of the
//! strands' angle, and a cable the same again for its hawsers. Then the yarns do not all take
//! their share at once, and a big rope shares worse than a small one: the realisation falls
//! slowly with size.

use crate::construction::Kind;
use crate::error::{positive, Error, Result};
use crate::fibre::Fibre;
use crate::rope::Rope;
use crate::yarn;

/// A rope's breaking force and the steps it is built up from.
#[derive(Debug, Clone, PartialEq)]
pub struct Strength {
    /// One yarn's breaking force, N.
    pub yarn: f64,
    /// Yarns in the whole rope.
    pub yarns: usize,
    /// Share of the yarns' strength left by their angle in the strand.
    pub strand: f64,
    /// Share left by the strands' angle in the rope.
    pub lay: f64,
    /// Share left by the hawsers' angle in a cable; one otherwise.
    pub cable: f64,
    /// Share realised by the yarns sharing the load, falling with size.
    pub realisation: f64,
    /// The rope's breaking force, N.
    pub force: f64,
}

impl Strength {
    /// The rope's strength as a share of all its yarns pulled straight.
    pub fn efficiency(&self) -> f64 {
        self.strand * self.lay * self.cable * self.realisation
    }
}

/// The share of their strength the yarns of a rope a diameter in metres across realise
/// together: nine tenths for a line, falling by a twentieth for each doubling past 10 mm,
/// to no less than six tenths.
pub fn realisation(diameter: f64) -> f64 {
    let mm = diameter * 1e3;
    (0.9 - 0.05 * (mm / 10.0).max(1.0).log2()).max(0.6)
}

/// A rope's breaking force, built up from its yarns.
pub fn breaking_force(rope: &Rope) -> Result<Strength> {
    let g = rope.geometry()?;
    let y = rope.yarn();
    let strands = rope.construction.kind.strands();
    let hawsers = if g.cable.is_some() { 3 } else { 1 };
    let yarns = strands * hawsers * rope.yarns;
    let strand = yarn::mean_cos_squared(rope.angles.strand);
    let lay = rope.angles.lay.cos().powi(2);
    let cable = if g.cable.is_some() {
        rope.angles.cable.cos().powi(2)
    } else {
        1.0
    };
    let real = realisation(g.diameter);
    let force = y.breaking_force() * yarns as f64 * strand * lay * cable * real;
    Ok(Strength {
        yarn: y.breaking_force(),
        yarns,
        strand,
        lay,
        cable,
        realisation: real,
        force,
    })
}

/// The guide constant for a fibre: newtons for each square millimetre of diameter in a
/// medium laid hawser, from the cordage tables' minimum breaking forces.
pub fn guide_constant(fibre: &Fibre) -> Result<f64> {
    let k = match fibre.name {
        "manila" => 62.5,
        "sisal" => 50.0,
        "hemp" => 60.0,
        "flax" => 60.0,
        "cotton" => 30.0,
        "coir" => 16.0,
        "jute" => 30.0,
        "nylon" => 190.0,
        "polyester" => 165.0,
        "polypropylene" => 100.0,
        "polyethylene" => 85.0,
        "hmpe" => 650.0,
        "aramid" => 450.0,
        other => {
            return Err(Error::spec(format!(
                "the tables give no guide figure for {other}"
            )))
        }
    };
    Ok(k)
}

/// The share of a hawser's guide figure another construction keeps.
pub fn construction_factor(kind: Kind) -> f64 {
    match kind {
        Kind::Hawser => 1.0,
        Kind::Shroud => 0.9,
        Kind::Cable => 0.65,
    }
}

/// The guide breaking force for a rope of a fibre, construction and diameter in metres, N.
pub fn guide(fibre: &Fibre, kind: Kind, diameter: f64) -> Result<f64> {
    positive("a rope diameter", diameter)?;
    let mm = diameter * 1e3;
    Ok(guide_constant(fibre)? * mm * mm * construction_factor(kind))
}

/// The old rule for a hemp or manila rope: breaking strain in long tons is the girth in
/// inches squared over three for manila and over four for tarred hemp, kept for checking old
/// specifications. Returns newtons.
pub fn old_rule(fibre: &Fibre, girth_inches: f64) -> Result<f64> {
    positive("a girth", girth_inches)?;
    let divisor = match fibre.name {
        "manila" => 3.0,
        "hemp" => 4.0,
        "sisal" => 3.5,
        other => {
            return Err(Error::spec(format!(
                "the old girth rule was only written for manila, hemp and sisal, not {other}"
            )))
        }
    };
    Ok(girth_inches * girth_inches / divisor * crate::units::TON * crate::units::G)
}

/// Where a rope spends its life, which sets how fast it weakens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exposure {
    /// Kept dry and dark, in a rope store.
    Stored,
    /// Under cover but in damp air, as in a boat shed or a bell tower.
    Sheltered,
    /// Out in sun and rain.
    Outdoors,
}

impl Exposure {
    /// Read an exposure by name.
    pub fn parse(text: &str) -> Result<Exposure> {
        match text.trim().to_ascii_lowercase().as_str() {
            "stored" | "store" | "indoors" | "dry" => Ok(Exposure::Stored),
            "sheltered" | "covered" | "shed" => Ok(Exposure::Sheltered),
            "outdoors" | "outside" | "exposed" | "weather" => Ok(Exposure::Outdoors),
            _ => Err(Error::Parse {
                what: "an exposure (stored, sheltered or outdoors)",
                text: text.to_string(),
            }),
        }
    }

    /// The name.
    pub fn name(self) -> &'static str {
        match self {
            Exposure::Stored => "stored",
            Exposure::Sheltered => "sheltered",
            Exposure::Outdoors => "outdoors",
        }
    }
}

/// The state a rope is in when it takes its load.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Condition {
    pub wet: bool,
    pub tarred: bool,
    /// Years since it was made.
    pub years: f64,
    pub exposure: Exposure,
}

impl Default for Condition {
    fn default() -> Condition {
        Condition {
            wet: false,
            tarred: false,
            years: 0.0,
            exposure: Exposure::Stored,
        }
    }
}

/// The share of its strength a tarred rope keeps: the tar protects a natural fibre from rot
/// but the heat of tarring and the tar's weight in the yarn cost about a fifth of its strength.
pub const TARRED: f64 = 0.8;

fn yearly_loss(fibre: &Fibre, exposure: Exposure, tarred: bool) -> f64 {
    use crate::fibre::Grade;
    let rate = |g: Grade| match g {
        Grade::Poor => 0.25,
        Grade::Fair => 0.10,
        Grade::Good => 0.05,
        Grade::Excellent => 0.02,
    };
    match exposure {
        Exposure::Stored => 0.01,
        Exposure::Sheltered => {
            if tarred {
                0.02
            } else {
                rate(fibre.rot) / 2.0
            }
        }
        Exposure::Outdoors => {
            let rot = if tarred { 0.04 } else { rate(fibre.rot) };
            rot.max(rate(fibre.sunlight))
        }
    }
}

/// The share of its new, dry strength a rope of a fibre keeps in a condition, with the steps
/// named for a report.
pub fn condition_factor(fibre: &Fibre, c: &Condition) -> Result<(f64, Vec<(String, f64)>)> {
    if !c.years.is_finite() || c.years < 0.0 {
        return Err(Error::range(format!(
            "a rope's age cannot be {} years",
            c.years
        )));
    }
    if c.tarred && fibre.origin == crate::fibre::Origin::Synthetic {
        return Err(Error::spec(format!(
            "{} is not tarred: tar is for natural fibre",
            fibre.name
        )));
    }
    let mut steps = Vec::new();
    if c.wet {
        steps.push(("wet".to_string(), fibre.wet));
    }
    if c.tarred {
        steps.push(("tarred".to_string(), TARRED));
    }
    if c.years > 0.0 {
        let loss = yearly_loss(fibre, c.exposure, c.tarred);
        let kept = (1.0 - loss).powf(c.years);
        steps.push((
            format!(
                "{} years {}, {}% a year",
                crate::units::fixed(c.years, 1),
                c.exposure.name(),
                crate::units::fixed(loss * 100.0, 0)
            ),
            kept,
        ));
    }
    let f = steps.iter().map(|(_, v)| v).product();
    Ok((f, steps))
}
