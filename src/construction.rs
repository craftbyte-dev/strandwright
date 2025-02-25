//! The ways strands are laid up into rope, and which way each stage is twisted.
//!
//! A hawser laid rope is three strands laid right handed. A shroud laid rope is four strands
//! laid round a heart, a thin rope filling the hole at the centre. A cable laid rope is three
//! hawser laid ropes laid up again, left handed. Every stage turns against the one before:
//! in a right laid hawser the yarns are Z, the strands S and the rope Z, and the opposing
//! twists are what keep it from coming apart.

use crate::error::{Error, Result};
use crate::yarn::Hand;

/// A construction of laid rope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Three strands.
    Hawser,
    /// Four strands round a heart.
    Shroud,
    /// Three hawser laid ropes laid together the other way.
    Cable,
}

impl Kind {
    /// Every construction.
    pub const ALL: [Kind; 3] = [Kind::Hawser, Kind::Shroud, Kind::Cable];

    /// Read a construction by its name or the trade's other words for it.
    pub fn parse(text: &str) -> Result<Kind> {
        match text.trim().to_ascii_lowercase().as_str() {
            "hawser" | "hawser laid" | "plain" | "plain laid" | "three strand" | "3 strand" => {
                Ok(Kind::Hawser)
            }
            "shroud" | "shroud laid" | "four strand" | "4 strand" => Ok(Kind::Shroud),
            "cable" | "cable laid" | "water laid" => Ok(Kind::Cable),
            _ => Err(Error::Parse {
                what: "a construction (hawser, shroud or cable)",
                text: text.to_string(),
            }),
        }
    }

    /// The name.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Hawser => "hawser",
            Kind::Shroud => "shroud",
            Kind::Cable => "cable",
        }
    }

    /// Strands laid together at the rope's own stage.
    pub fn strands(self) -> usize {
        match self {
            Kind::Hawser | Kind::Cable => 3,
            Kind::Shroud => 4,
        }
    }

    /// True when the strands are laid round a heart.
    pub fn has_heart(self) -> bool {
        self == Kind::Shroud
    }

    /// The stages from the yarn up, as (name, members twisted together at that stage).
    /// A yarn's members are fibres, so its count is none.
    pub fn stages(self) -> Vec<(&'static str, Option<usize>)> {
        let mut v = vec![
            ("yarn", None),
            ("strand", None),
            ("rope", Some(self.strands())),
        ];
        if self == Kind::Cable {
            v[2].0 = "hawser";
            v.push(("cable", Some(3)));
        }
        v
    }

    /// What the construction is for.
    pub fn note(self) -> &'static str {
        match self {
            Kind::Hawser => "the common rope: the strongest laid rope for its weight",
            Kind::Shroud => "rounder and more flexible, for standing work; weaker for its size",
            Kind::Cable => "stretchy and slow to kink, for anchor cables and towing; weakest",
        }
    }
}

/// A construction and the hand the finished rope is laid in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Construction {
    pub kind: Kind,
    /// The hand of the outermost stage: Z for an ordinary right laid rope.
    pub lay: Hand,
}

impl Construction {
    /// A construction laid in its usual hand: right for hawser and shroud, left for cable.
    pub fn usual(kind: Kind) -> Construction {
        let lay = match kind {
            Kind::Cable => Hand::S,
            _ => Hand::Z,
        };
        Construction { kind, lay }
    }

    /// The hand of every stage, yarn first. The outermost is the rope's lay; each stage
    /// inward turns the other way.
    pub fn hands(&self) -> Vec<Hand> {
        let n = self.kind.stages().len();
        let mut hands = vec![self.lay; n];
        for i in (0..n - 1).rev() {
            hands[i] = hands[i + 1].opposite();
        }
        hands
    }

    /// The hand of the yarn.
    pub fn yarn_hand(&self) -> Hand {
        self.hands()[0]
    }

    /// A description such as "hawser laid, Z (right hand); yarn Z, strand S, rope Z".
    pub fn describe(&self) -> String {
        let side = match self.lay {
            Hand::Z => "right hand",
            Hand::S => "left hand",
        };
        let stages: Vec<String> = self
            .kind
            .stages()
            .iter()
            .zip(self.hands())
            .map(|((name, _), h)| format!("{name} {}", h.letter()))
            .collect();
        format!(
            "{} laid, {} ({side}); {}",
            self.kind.name(),
            self.lay.letter(),
            stages.join(", ")
        )
    }
}
