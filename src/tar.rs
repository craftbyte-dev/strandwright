//! Tarring: how much tar the yarn takes, what it costs the rope in strength, and how long the
//! yarn spends going through the kettle.
//!
//! Natural fibre rope for work in the wet was tarred in the yarn, drawn through a kettle of
//! hot Stockholm tar and between nippers that wring the surplus back. The tar keeps out rot
//! but the heat and the tar's weight in the yarn cost some strength, the more tar the more.

use crate::error::{positive, Error, Result};
use crate::fibre::{Fibre, Origin};

/// How heavily yarn is tarred.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// A dressing to keep the surface dry.
    Light,
    /// The usual tarring for running rigging.
    Half,
    /// Tarred through, for standing rigging and cables.
    Full,
}

impl Level {
    /// Every level, lightest first.
    pub const ALL: [Level; 3] = [Level::Light, Level::Half, Level::Full];

    /// Read a level.
    pub fn parse(text: &str) -> Result<Level> {
        match text.trim().to_ascii_lowercase().as_str() {
            "light" | "dressed" => Ok(Level::Light),
            "half" | "half tarred" | "medium" => Ok(Level::Half),
            "full" | "fully tarred" | "full tarred" | "heavy" => Ok(Level::Full),
            _ => Err(Error::Parse {
                what: "a tarring (light, half or full)",
                text: text.to_string(),
            }),
        }
    }

    /// The name.
    pub fn name(self) -> &'static str {
        match self {
            Level::Light => "light",
            Level::Half => "half",
            Level::Full => "full",
        }
    }

    /// Tar taken up, as a share of the yarn's own weight.
    pub fn take_up(self) -> f64 {
        match self {
            Level::Light => 0.06,
            Level::Half => 0.10,
            Level::Full => 0.18,
        }
    }

    /// The share of its strength the rope keeps.
    pub fn strength_kept(self) -> f64 {
        match self {
            Level::Light => 0.93,
            Level::Half => 0.88,
            Level::Full => 0.80,
        }
    }
}

/// Refuse tar for a fibre that does not take it.
pub fn check_fibre(fibre: &Fibre) -> Result<()> {
    if fibre.origin == Origin::Synthetic {
        return Err(Error::spec(format!(
            "{} is not tarred: tar is for natural fibre",
            fibre.name
        )));
    }
    Ok(())
}

/// The tar in kilograms that yarn of a weight takes up at a level.
pub fn tar_for(yarn_mass: f64, level: Level) -> Result<f64> {
    positive("a yarn weight", yarn_mass)?;
    Ok(yarn_mass * level.take_up())
}

/// The kettle charge: tar taken up plus what is lost to the nippers' drip, the skimming and
/// the bottom of the kettle, a sixth again.
pub fn kettle_charge(taken: f64) -> f64 {
    taken * 7.0 / 6.0
}

/// Minutes to draw a length of yarn in metres through the kettle at a speed in metres a
/// minute, a number of ends at a time.
pub fn kettle_minutes(yarn_length: f64, speed: f64, ends: usize) -> Result<f64> {
    positive("a yarn length", yarn_length)?;
    positive("a drawing speed", speed)?;
    if ends == 0 {
        return Err(Error::range("the kettle needs at least one end through it"));
    }
    Ok(yarn_length / (speed * ends as f64))
}

/// The weight a metre of tarred rope, from the untarred weight.
pub fn tarred_mass(mass: f64, level: Level) -> f64 {
    mass * (1.0 + level.take_up())
}
