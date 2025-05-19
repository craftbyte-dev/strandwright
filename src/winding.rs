//! Coiling and reeling: how big a coil a length of rope makes, and how much rope a reel holds.
//!
//! A coil is wound round a former and tied off; its turns lie close but not neatly, so the
//! rope fills about three quarters of the coil's volume. A reel is wound layer by layer
//! across its barrel, each layer's turns side by side and one rope's width further out than
//! the layer below, and is never filled to the flange: two diameters are left clear so the
//! rope does not ride off the edge.

use std::f64::consts::PI;

use crate::error::{positive, Error, Result};

/// The share of a coil's volume that is rope.
pub const COIL_FILL: f64 = 0.75;
/// Rope diameters left clear below a reel's flange rim.
pub const FREEBOARD: f64 = 2.0;
/// The largest reel, flange or width, in metres.
pub const LARGEST_REEL: f64 = 10.0;

/// A coil of rope wound round a former.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coil {
    /// Inside diameter, the former's, m.
    pub inside: f64,
    /// Height of the coil along its axis, m.
    pub height: f64,
    /// Outside diameter, m.
    pub outside: f64,
    /// Rope in it, m.
    pub length: f64,
}

/// The coil a length of rope of a diameter makes round a former of a diameter, wound to a
/// height.
pub fn coil(length: f64, diameter: f64, inside: f64, height: f64) -> Result<Coil> {
    positive("a rope length", length)?;
    positive("a rope diameter", diameter)?;
    positive("a former's diameter", inside)?;
    positive("a coil's height", height)?;
    if height < diameter {
        return Err(Error::range("a coil must be at least one rope high"));
    }
    let volume = length * PI / 4.0 * diameter * diameter / COIL_FILL;
    let outside = (inside * inside + 4.0 * volume / (PI * height)).sqrt();
    Ok(Coil {
        inside,
        height,
        outside,
        length,
    })
}

/// A reel's size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reel {
    /// Flange diameter, m.
    pub flange: f64,
    /// Barrel diameter, m.
    pub barrel: f64,
    /// Width between the flanges, m.
    pub width: f64,
}

/// One layer on a reel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layer {
    /// Diameter the rope's centres lie on, m.
    pub pitch: f64,
    /// Turns side by side across the reel.
    pub turns: usize,
    /// Rope in the layer, m.
    pub length: f64,
}

impl Reel {
    /// A reel of a flange, barrel and width.
    pub fn new(flange: f64, barrel: f64, width: f64) -> Result<Reel> {
        positive("a flange diameter", flange)?;
        positive("a barrel diameter", barrel)?;
        positive("a reel's width", width)?;
        if barrel >= flange {
            return Err(Error::range(
                "a reel's barrel must be smaller than its flanges",
            ));
        }
        if flange > LARGEST_REEL || width > LARGEST_REEL {
            return Err(Error::range(format!(
                "a reel more than {LARGEST_REEL:.0} m across is bigger than any cable drum"
            )));
        }
        Ok(Reel {
            flange,
            barrel,
            width,
        })
    }

    /// The layers of a rope of a diameter that fit, from the barrel out.
    pub fn layers(&self, diameter: f64) -> Result<Vec<Layer>> {
        positive("a rope diameter", diameter)?;
        let turns = (self.width / diameter).floor() as usize;
        if turns == 0 {
            return Err(Error::range("the rope is wider than the reel"));
        }
        let limit = self.flange - 2.0 * FREEBOARD * diameter;
        let mut layers = Vec::new();
        let mut k = 0;
        loop {
            let outside = self.barrel + 2.0 * diameter * (k + 1) as f64;
            if outside > limit {
                break;
            }
            let pitch = self.barrel + diameter * (2 * k + 1) as f64;
            layers.push(Layer {
                pitch,
                turns,
                length: PI * pitch * turns as f64,
            });
            k += 1;
        }
        Ok(layers)
    }

    /// The rope of a diameter the reel holds, m.
    pub fn capacity(&self, diameter: f64) -> Result<f64> {
        Ok(self.layers(diameter)?.iter().map(|l| l.length).sum())
    }

    /// How a length of rope lies on the reel: the layers it takes, the last one partly
    /// filled, and the outside diameter of the rope. Refused when it does not fit.
    pub fn wind(&self, diameter: f64, length: f64) -> Result<(usize, f64)> {
        positive("a rope length", length)?;
        let layers = self.layers(diameter)?;
        let mut left = length;
        for (i, l) in layers.iter().enumerate() {
            if left <= l.length {
                return Ok((i + 1, l.pitch + diameter));
            }
            left -= l.length;
        }
        Err(Error::range(format!(
            "{length:.0} m will not go on the reel, which holds {:.0} m",
            length - left
        )))
    }
}
