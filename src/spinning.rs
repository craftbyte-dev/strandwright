//! Spinning rope yarn: by hand on the walk, or on a frame.
//!
//! A hand spinner wraps a bundle of dressed fibre round the waist, hooks a few fibres to a
//! whirl on the spinning wheel at the head of the walk, and walks backwards down the walk
//! paying out fibre while a boy turns the wheel. The twist in each metre is the whirl's turns
//! for each metre walked, so the spinner's pace and the wheel's speed must keep step. At the
//! foot the yarn is hooked off and the spinner walks back up for the next, which is about as
//! long again as the spinning.

use crate::error::{fraction, positive, Result};

/// Share of a hand spinner's day spent spinning rather than walking back and hooking off.
pub const HAND_SHARE: f64 = 0.5;

/// A hand spinner on the walk.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hand {
    /// Pace walking backwards while spinning, m/s.
    pub pace: f64,
    /// Turns of the whirl for each turn of the wheel.
    pub ratio: f64,
    /// Share of the day spent spinning.
    pub share: f64,
}

impl Hand {
    /// A spinner at a pace with a wheel geared at a ratio.
    pub fn new(pace: f64, ratio: f64) -> Result<Hand> {
        positive("a spinner's pace", pace)?;
        positive("a wheel's gearing", ratio)?;
        Ok(Hand {
            pace,
            ratio,
            share: HAND_SHARE,
        })
    }

    /// The wheel's turns a minute that put a twist in turns a metre into the yarn.
    pub fn wheel_rpm(&self, twist: f64) -> f64 {
        twist * self.pace * 60.0 / self.ratio
    }

    /// The twist the wheel puts in at a speed in turns a minute.
    pub fn twist_at(&self, wheel_rpm: f64) -> f64 {
        wheel_rpm * self.ratio / (self.pace * 60.0)
    }

    /// Yarn spun in an hour, m, the walks back included.
    pub fn metres_an_hour(&self) -> f64 {
        self.pace * 3600.0 * self.share
    }

    /// Yarn of a count spun in an hour, kg.
    pub fn kg_an_hour(&self, tex: f64) -> f64 {
        self.metres_an_hour() * tex * 1e-6
    }

    /// Hours to spin the yarn of a walk's length a number of times over.
    pub fn hours_for(&self, yarns: usize, length: f64) -> f64 {
        yarns as f64 * length / self.metres_an_hour()
    }
}

/// A spinning frame: the flyer twists the yarn as the rollers deliver it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// Rollers' delivery, m/s.
    pub delivery: f64,
    /// Share of the time the frame runs, stops for doffing and breaks aside.
    pub efficiency: f64,
}

impl Frame {
    /// A frame delivering at a speed and running for a share of the time.
    pub fn new(delivery: f64, efficiency: f64) -> Result<Frame> {
        positive("a frame's delivery", delivery)?;
        fraction("a frame's efficiency", efficiency)?;
        Ok(Frame {
            delivery,
            efficiency,
        })
    }

    /// The flyer's turns a minute for a twist in turns a metre.
    pub fn flyer_rpm(&self, twist: f64) -> f64 {
        twist * self.delivery * 60.0
    }

    /// Yarn of a count spun in an hour, kg.
    pub fn kg_an_hour(&self, tex: f64) -> f64 {
        self.delivery * 3600.0 * self.efficiency * tex * 1e-6
    }
}
