//! Splicing: how many tucks a splice wants, how much rope it takes, and the length to cut for
//! a finished rope with spliced ends.
//!
//! A natural fibre grips itself, so three full tucks hold an eye. A smooth synthetic slips,
//! and wants five; the slipperiest high modulus fibres want six. Every tuck takes about four
//! rope diameters of each strand as it goes under the strand of the standing part and round,
//! and the ends want a further two diameters to finish and whip. The figures are the riggers'
//! rules of thumb for three strand rope, which is all this crate lays.

use std::f64::consts::PI;

use crate::error::{not_negative, positive, Error, Result};
use crate::fibre::{Fibre, Origin};

/// Diameters of strand each tuck takes.
pub const PER_TUCK: f64 = 4.0;
/// Diameters of strand left to finish and whip the ends.
pub const FINISH: f64 = 2.0;
/// Diameters of rope each round of tucks covers along the standing part.
pub const ALONG: f64 = 1.5;

/// The kinds of splice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// An eye turned back into the rope's own end.
    Eye,
    /// Two ends married and tucked each way: strong, but twice as thick.
    Short,
    /// Two ends unlaid a long way and their strands laid in each other's place: no thicker
    /// than the rope, so it runs through a block.
    Long,
    /// The end crowned and tucked back to stop it fraying.
    Back,
}

impl Kind {
    /// Read a splice by name.
    pub fn parse(text: &str) -> Result<Kind> {
        match text.trim().to_ascii_lowercase().as_str() {
            "eye" | "eye splice" => Ok(Kind::Eye),
            "short" | "short splice" => Ok(Kind::Short),
            "long" | "long splice" => Ok(Kind::Long),
            "back" | "back splice" | "crown" => Ok(Kind::Back),
            _ => Err(Error::Parse {
                what: "a splice (eye, short, long or back)",
                text: text.to_string(),
            }),
        }
    }

    /// The name.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Eye => "eye splice",
            Kind::Short => "short splice",
            Kind::Long => "long splice",
            Kind::Back => "back splice",
        }
    }
}

/// The full tucks a splice in a fibre wants.
pub fn tucks(fibre: &Fibre) -> usize {
    match fibre.origin {
        Origin::Natural => 3,
        Origin::Synthetic if fibre.elongation < 0.05 => 6,
        Origin::Synthetic => 5,
    }
}

/// What a splice takes.
#[derive(Debug, Clone, PartialEq)]
pub struct Splice {
    pub kind: Kind,
    pub tucks: usize,
    /// Strand unlaid from each end spliced, m.
    pub unlay: f64,
    /// Length of the splice along the rope, m.
    pub length: f64,
    /// Rope used up by the splice and its eye, beyond the finished length, m.
    pub consumed: f64,
    /// Inside length of the eye, m; none for a splice that is not an eye.
    pub eye: Option<f64>,
}

/// A splice of a kind in a rope of a fibre and diameter in metres. An eye splice needs the
/// eye's inside length; the long splice unlays each end six lays of a lay length.
pub fn splice(
    kind: Kind,
    fibre: &Fibre,
    diameter: f64,
    lay: f64,
    eye: Option<f64>,
) -> Result<Splice> {
    positive("a rope diameter", diameter)?;
    positive("a lay length", lay)?;
    let n = tucks(fibre);
    let d = diameter;
    let tail = n as f64 * PER_TUCK * d + FINISH * d;
    let along = n as f64 * ALONG * d;
    let (unlay, length, consumed, eye) = match kind {
        Kind::Eye => {
            let inside = eye.ok_or_else(|| Error::spec("an eye splice needs the eye's size"))?;
            positive("an eye's inside length", inside)?;
            // the eye's own rope is twice its inside length and a half turn round the end
            let round = 2.0 * inside + PI * d;
            (tail, along, round + tail, Some(inside))
        }
        Kind::Short => (tail, 2.0 * along, 2.0 * tail, None),
        Kind::Long => {
            let unlay = 6.0 * lay + FINISH * d;
            (unlay, 12.0 * lay, 2.0 * unlay - 6.0 * lay, None)
        }
        Kind::Back => (tail, along, tail + PI * d, None),
    };
    Ok(Splice {
        kind,
        tucks: n,
        unlay,
        length,
        consumed,
        eye,
    })
}

/// The eye that fits round a thimble or a pin of a diameter, as an inside length: half the
/// circle round it with the rope's own thickness.
pub fn eye_for_pin(pin: f64, diameter: f64) -> Result<f64> {
    positive("a pin diameter", pin)?;
    positive("a rope diameter", diameter)?;
    Ok(PI * (pin + diameter) / 2.0)
}

/// The rope to cut for a finished length between the ends of eyes or the far ends of splices,
/// given what each end's splice uses up.
pub fn cut_length(finished: f64, ends: &[&Splice]) -> Result<f64> {
    positive("a finished length", finished)?;
    let mut cut = finished;
    for s in ends {
        not_negative("rope used by a splice", s.consumed)?;
        cut += match s.kind {
            // an eye's inside length is part of the finished length measured to its end
            Kind::Eye => s.consumed - s.eye.unwrap_or(0.0),
            _ => s.consumed,
        };
    }
    Ok(cut)
}
