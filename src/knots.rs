//! What a knot or a splice leaves of a rope's strength, and the factor a working load is kept
//! under for each use.
//!
//! A rope breaks where it bends hardest, and every knot bends it hard: most keep only half
//! to two thirds of the rope's strength. A splice turns the strands back into the rope and
//! keeps nearly all of it. The figures are the ones the rigging handbooks quote for laid
//! rope; they scatter widely in tests, so a working load is always kept well below them.

use crate::error::{Error, Result};

/// A way of ending, joining or making fast a rope.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Termination {
    pub name: &'static str,
    /// Share of the rope's strength it keeps.
    pub efficiency: f64,
    /// True for a splice, false for a knot.
    pub splice: bool,
    pub note: &'static str,
}

const TERMINATIONS: &[Termination] = &[
    Termination {
        name: "eye splice",
        efficiency: 0.90,
        splice: true,
        note: "the strongest way to make an eye",
    },
    Termination {
        name: "eye splice with thimble",
        efficiency: 0.95,
        splice: true,
        note: "the thimble keeps the eye from nipping",
    },
    Termination {
        name: "long splice",
        efficiency: 0.87,
        splice: true,
        note: "joins two ends without thickening; runs through a block",
    },
    Termination {
        name: "short splice",
        efficiency: 0.85,
        splice: true,
        note: "a quick strong join, but doubles the rope's girth",
    },
    Termination {
        name: "figure eight loop",
        efficiency: 0.80,
        splice: false,
        note: "the strongest common loop knot",
    },
    Termination {
        name: "double fisherman",
        efficiency: 0.65,
        splice: false,
        note: "a secure bend that jams",
    },
    Termination {
        name: "round turn and two half hitches",
        efficiency: 0.65,
        splice: false,
        note: "made fast to a ring or post under load",
    },
    Termination {
        name: "timber hitch",
        efficiency: 0.65,
        splice: false,
        note: "for hauling a spar or log",
    },
    Termination {
        name: "bowline",
        efficiency: 0.60,
        splice: false,
        note: "a loop that does not slip or jam",
    },
    Termination {
        name: "clove hitch",
        efficiency: 0.60,
        splice: false,
        note: "quick, but slips on a smooth post",
    },
    Termination {
        name: "sheet bend",
        efficiency: 0.50,
        splice: false,
        note: "joins ropes of different sizes",
    },
    Termination {
        name: "overhand knot",
        efficiency: 0.50,
        splice: false,
        note: "a stopper; halves the rope",
    },
    Termination {
        name: "reef knot",
        efficiency: 0.45,
        splice: false,
        note: "for tying in reefs, never for joining ropes under load",
    },
];

/// Every knot and splice, strongest first.
pub fn all() -> &'static [Termination] {
    TERMINATIONS
}

/// A knot or splice by name, in any case; "figure 8" for "figure eight".
pub fn named(name: &str) -> Result<&'static Termination> {
    let key = name
        .trim()
        .to_ascii_lowercase()
        .replace('8', "eight")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    TERMINATIONS
        .iter()
        .find(|t| t.name == key)
        .or_else(|| TERMINATIONS.iter().find(|t| t.name.starts_with(&key)))
        .ok_or_else(|| Error::Parse {
            what: "a knot or splice",
            text: name.to_string(),
        })
}

/// What a rope is used for, and the factor its working load is kept under its strength.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Use {
    pub name: &'static str,
    /// Breaking force over working load.
    pub factor: f64,
    pub note: &'static str,
}

const USES: &[Use] = &[
    Use {
        name: "mooring",
        factor: 3.0,
        note: "steady pull, the rope inspected often",
    },
    Use {
        name: "static",
        factor: 5.0,
        note: "a steady load with no shock: guys, lashings",
    },
    Use {
        name: "towing",
        factor: 5.0,
        note: "a pull that surges",
    },
    Use {
        name: "lifting",
        factor: 7.0,
        note: "slings and hoisting goods, as the sling standards ask",
    },
    Use {
        name: "shock",
        factor: 10.0,
        note: "loads that snatch or drop",
    },
    Use {
        name: "people",
        factor: 12.0,
        note: "anything a person hangs from or is hoisted by",
    },
];

/// Every use, the lowest factor first.
pub fn uses() -> &'static [Use] {
    USES
}

/// A use by name.
pub fn use_named(name: &str) -> Result<&'static Use> {
    let key = name.trim().to_ascii_lowercase();
    USES.iter()
        .find(|u| u.name == key)
        .ok_or_else(|| Error::Parse {
            what: "a use (mooring, static, towing, lifting, shock or people)",
            text: name.to_string(),
        })
}

/// The working load for a breaking force, a termination's share and a use's factor, N.
pub fn working_load(breaking: f64, termination: Option<&Termination>, use_: &Use) -> f64 {
    breaking * termination.map_or(1.0, |t| t.efficiency) / use_.factor
}

/// The share of its strength a rope keeps bent round a pin or sheave of a diameter: a rope
/// bent round its own thickness keeps half, and the loss falls with the square root of the
/// ratio of pin to rope.
pub fn bend_efficiency(pin: f64, rope: f64) -> Result<f64> {
    crate::error::positive("a pin diameter", pin)?;
    crate::error::positive("a rope diameter", rope)?;
    let ratio = pin / rope;
    Ok((1.0 - 0.5 / ratio.sqrt()).clamp(0.0, 1.0))
}
