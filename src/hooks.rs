//! Turning the hooks: the turns that form the strands and lay them into rope.
//!
//! At the head of the walk each strand hangs on a forming hook. Turning the hooks puts the
//! fore-turn into the strands, and the strands shorten as they twist, dragging the sledge at
//! the foot up the walk. Then the strands are brought together on the sledge's one laying
//! hook, the top is set between them, and the laying hook turns the other way: the strands
//! close up behind the top as it runs up to the head, and shorten again.
//!
//! As the strands are laid each one is turned bodily with the rope, which takes one turn of
//! its own twist out for every turn of lay. Either the forming hooks keep turning while the
//! rope is laid, giving back that twist (the after-turn), or the strands are hardened first
//! with the extra turns already in them.

use crate::error::{positive, Error, Result};
use crate::rope::Geometry;

/// How the twist the lay takes out of the strands is put back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// The forming hooks keep turning while the rope is laid.
    AfterTurn,
    /// The strands are hardened with the extra turns before laying begins.
    HardenFirst,
}

impl Method {
    /// Read a method by name.
    pub fn parse(text: &str) -> Result<Method> {
        match text.trim().to_ascii_lowercase().as_str() {
            "after-turn" | "afterturn" | "after turn" => Ok(Method::AfterTurn),
            "harden" | "harden-first" | "harden first" | "hardening" => Ok(Method::HardenFirst),
            _ => Err(Error::Parse {
                what: "a method (after-turn or harden-first)",
                text: text.to_string(),
            }),
        }
    }

    /// The name.
    pub fn name(self) -> &'static str {
        match self {
            Method::AfterTurn => "after-turn",
            Method::HardenFirst => "harden-first",
        }
    }
}

/// The turns and travel of one rope on the walk, for each hawser of a cable.
#[derive(Debug, Clone, PartialEq)]
pub struct Turns {
    /// Yarn drawn out, the length of each strand before forming, m.
    pub drawn: f64,
    /// Each strand after forming, m.
    pub strand: f64,
    /// The rope after laying, m.
    pub rope: f64,
    /// Turns of each forming hook before laying.
    pub forming: f64,
    /// Turns of the laying hook on the sledge.
    pub laying: f64,
    /// Turns of each forming hook while the rope is laid.
    pub after: f64,
    pub method: Method,
}

impl Turns {
    /// How far the sledge travels up the walk while the strands form, m.
    pub fn forming_travel(&self) -> f64 {
        self.drawn - self.strand
    }

    /// How far the sledge travels while the rope is laid, m.
    pub fn laying_travel(&self) -> f64 {
        self.strand - self.rope
    }

    /// Every turn of a forming hook, before and during laying.
    pub fn forming_total(&self) -> f64 {
        self.forming + self.after
    }

    /// Minutes to form and lay the rope with forming hooks at one speed and the laying hook at
    /// another, both in turns a minute. With the after-turn, the forming hooks turn during
    /// laying as well, and laying goes at the pace of the slower.
    pub fn minutes(&self, forming_rpm: f64, laying_rpm: f64) -> Result<f64> {
        positive("the forming hook speed", forming_rpm)?;
        positive("the laying hook speed", laying_rpm)?;
        let laying = match self.method {
            Method::AfterTurn => (self.laying / laying_rpm).max(self.after / forming_rpm),
            Method::HardenFirst => self.laying / laying_rpm,
        };
        Ok(self.forming / forming_rpm + laying)
    }
}

/// The turns to make a rope from yarn drawn out to a length in metres.
pub fn turns(g: &Geometry, drawn: f64, method: Method) -> Result<Turns> {
    positive("the length drawn out", drawn)?;
    let strand = drawn / g.strand_take_up;
    let laid = strand / g.lay_take_up;
    let laying = laid / g.lay_length;
    let kept = g.strand_twist * strand;
    let (forming, after) = match method {
        Method::AfterTurn => (kept, laying),
        Method::HardenFirst => (kept + laying, 0.0),
    };
    Ok(Turns {
        drawn,
        strand,
        rope: laid,
        forming,
        laying,
        after,
        method,
    })
}

/// The cable's own laying, for the three hawsers once they are made, from hawsers of a
/// length: the turns of the cable's laying hook and how long the cable comes out.
pub fn cable_turns(g: &Geometry, hawser: f64) -> Result<(f64, f64)> {
    let c = g
        .cable
        .ok_or_else(|| Error::spec("only a cable has a second laying"))?;
    positive("a hawser length", hawser)?;
    let cable = hawser / c.take_up;
    Ok((cable / c.lay, cable))
}

/// Turns of a hand crank for a number of hook turns, through a gear of `ratio` hook turns for
/// each turn of the crank.
pub fn crank_turns(hook_turns: f64, ratio: f64) -> Result<f64> {
    positive("a gear ratio", ratio)?;
    Ok(hook_turns / ratio)
}

/// One line of a laying tally: how far the top has run from the sledge, the rope laid behind
/// it, and the laying hook's turns so far.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tally {
    /// Share of the laying done.
    pub share: f64,
    /// The top's distance from the sledge's starting place, m.
    pub top: f64,
    /// Rope laid behind the top, m.
    pub laid: f64,
    /// Turns of the laying hook so far.
    pub turns: f64,
}

/// A tally of the laying in `steps` even parts: the crew marks the walk at each and checks
/// the turns as the top passes. The sledge comes up as the rope shortens, so the top's place
/// is the strand's length laid less the sledge's travel so far.
pub fn tally(t: &Turns, steps: usize) -> Result<Vec<Tally>> {
    if steps == 0 || steps > 100 {
        return Err(Error::range("a tally has from 1 to 100 steps"));
    }
    Ok((0..=steps)
        .map(|k| {
            let share = k as f64 / steps as f64;
            let laid = t.rope * share;
            let travel = t.laying_travel() * share;
            Tally {
                share,
                top: laid + travel,
                laid,
                turns: t.laying * share,
            }
        })
        .collect())
}
