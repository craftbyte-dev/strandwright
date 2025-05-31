//! The fibres rope is made from, with the properties the rope sums draw on.
//!
//! Figures are for the fibre as it comes to the ropewalk, conditioned at 65 per cent relative
//! humidity and 20 C. A natural fibre varies with the crop and the grade far more than any
//! table can show, so these are working middles drawn from the textile handbooks, not limits
//! to design to; a ropery that tests its own yarn should put its own figures in the order book.

use crate::error::{Error, Result};

/// Where a fibre comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// A leaf or bast fibre, cut to the length the plant grew it.
    Natural,
    /// Spun from a polymer melt, in any length the maker wants.
    Synthetic,
}

/// How well a fibre stands up to sunlight, rot or wear, as the trade grades it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grade {
    Poor,
    Fair,
    Good,
    Excellent,
}

impl Grade {
    /// The grade as a word for a table.
    pub fn word(self) -> &'static str {
        match self {
            Grade::Poor => "poor",
            Grade::Fair => "fair",
            Grade::Good => "good",
            Grade::Excellent => "excellent",
        }
    }
}

/// One fibre.
#[derive(Debug, Clone, PartialEq)]
pub struct Fibre {
    /// The name a ropemaker uses.
    pub name: &'static str,
    /// Other names it is ordered under, lower case.
    pub aliases: &'static [&'static str],
    pub origin: Origin,
    /// Density of the fibre substance, kg/m3.
    pub density: f64,
    /// Breaking tenacity of a single fibre, dry, N/tex.
    pub tenacity: f64,
    /// Wet strength as a fraction of dry: bast fibres are stronger wet.
    pub wet: f64,
    /// Strain at break, as a fraction.
    pub elongation: f64,
    /// Moisture regain at 65 per cent humidity, as a fraction of the dry weight.
    pub regain: f64,
    /// Typical length of a fibre in metres; none for a continuous filament.
    pub staple: Option<f64>,
    /// True when a rope of it floats in sea water, hollow fibres and trapped air included.
    pub floats: bool,
    /// The temperature it melts or chars at, C.
    pub melts: f64,
    pub sunlight: Grade,
    pub rot: Grade,
    pub wear: Grade,
    /// The cordage tables' minimum breaking force for a medium laid hawser of it, newtons for
    /// each square millimetre of diameter; nought when the tables give none.
    pub guide: f64,
    /// What a ropemaker should know about it.
    pub note: &'static str,
}

impl Fibre {
    /// Breaking stress of the fibre substance in pascals: tenacity times density.
    pub fn stress(&self) -> f64 {
        self.tenacity * self.density * 1e6
    }

    /// Breaking length in kilometres: how long a hanging fibre may be before it breaks under
    /// its own weight.
    pub fn breaking_length(&self) -> f64 {
        self.tenacity / crate::units::G * 1e3
    }

    /// Strength wet or dry as a fraction of the conditioned figure.
    pub fn wet_factor(&self, wet: bool) -> f64 {
        if wet {
            self.wet
        } else {
            1.0
        }
    }

    /// True when the fibre is cut to a staple length and holds in a yarn by twist alone.
    pub fn is_staple(&self) -> bool {
        self.staple.is_some()
    }
}

const NATURAL: &[Fibre] = &[
    Fibre {
        name: "manila",
        aliases: &["abaca", "manila hemp"],
        origin: Origin::Natural,
        density: 1500.0,
        tenacity: 0.36,
        wet: 1.0,
        elongation: 0.03,
        regain: 0.10,
        staple: Some(2.0),
        floats: false,
        melts: 200.0,
        sunlight: Grade::Good,
        rot: Grade::Fair,
        wear: Grade::Good,
        guide: 62.5,
        note: "the best of the hard fibres: long, smooth and even; the standard of natural rope",
    },
    Fibre {
        name: "sisal",
        aliases: &["agave"],
        origin: Origin::Natural,
        density: 1450.0,
        tenacity: 0.28,
        wet: 0.95,
        elongation: 0.025,
        regain: 0.11,
        staple: Some(0.9),
        floats: false,
        melts: 200.0,
        sunlight: Grade::Good,
        rot: Grade::Fair,
        wear: Grade::Fair,
        guide: 50.0,
        note: "a stiffer, hairier hard fibre; about four fifths the strength of manila",
    },
    Fibre {
        name: "hemp",
        aliases: &["soft hemp", "russian hemp", "true hemp"],
        origin: Origin::Natural,
        density: 1480.0,
        tenacity: 0.36,
        wet: 1.1,
        elongation: 0.02,
        regain: 0.12,
        staple: Some(1.5),
        floats: false,
        melts: 200.0,
        sunlight: Grade::Good,
        rot: Grade::Poor,
        wear: Grade::Good,
        guide: 60.0,
        note: "the old cordage fibre of the navies; rots unless tarred, stronger wet",
    },
    Fibre {
        name: "flax",
        aliases: &["linen"],
        origin: Origin::Natural,
        density: 1500.0,
        tenacity: 0.38,
        wet: 1.2,
        elongation: 0.02,
        regain: 0.12,
        staple: Some(0.5),
        floats: false,
        melts: 200.0,
        sunlight: Grade::Fair,
        rot: Grade::Fair,
        wear: Grade::Good,
        guide: 60.0,
        note: "fine and strong, for lines, twines and bolt rope rather than heavy cordage",
    },
    Fibre {
        name: "cotton",
        aliases: &[],
        origin: Origin::Natural,
        density: 1540.0,
        tenacity: 0.30,
        wet: 1.1,
        elongation: 0.07,
        regain: 0.085,
        staple: Some(0.028),
        floats: false,
        melts: 150.0,
        sunlight: Grade::Fair,
        rot: Grade::Poor,
        wear: Grade::Fair,
        guide: 30.0,
        note: "soft and kind to the hand; short staple, so weak for its size in rope",
    },
    Fibre {
        name: "coir",
        aliases: &["coco", "coconut"],
        origin: Origin::Natural,
        density: 1150.0,
        tenacity: 0.13,
        wet: 0.9,
        elongation: 0.30,
        regain: 0.10,
        staple: Some(0.2),
        floats: true,
        melts: 200.0,
        sunlight: Grade::Good,
        rot: Grade::Excellent,
        wear: Grade::Poor,
        guide: 16.0,
        note: "weak and stretchy but floats and shrugs off salt water; warps and fenders",
    },
    Fibre {
        name: "jute",
        aliases: &["hessian"],
        origin: Origin::Natural,
        density: 1460.0,
        tenacity: 0.20,
        wet: 0.9,
        elongation: 0.015,
        regain: 0.1375,
        staple: Some(2.0),
        floats: false,
        melts: 200.0,
        sunlight: Grade::Poor,
        rot: Grade::Poor,
        wear: Grade::Poor,
        guide: 30.0,
        note: "cheap and soft; packing cords, garden twine and the cores of wire rope",
    },
];

const SYNTHETIC: &[Fibre] = &[
    Fibre {
        name: "nylon",
        aliases: &["polyamide", "nylon 6.6", "pa"],
        origin: Origin::Synthetic,
        density: 1140.0,
        tenacity: 0.78,
        wet: 0.88,
        elongation: 0.18,
        regain: 0.04,
        staple: None,
        floats: false,
        melts: 258.0,
        sunlight: Grade::Fair,
        rot: Grade::Excellent,
        wear: Grade::Good,
        guide: 190.0,
        note: "the strongest and stretchiest of the common fibres; mooring and towing lines",
    },
    Fibre {
        name: "polyester",
        aliases: &["pet", "terylene", "dacron"],
        origin: Origin::Synthetic,
        density: 1380.0,
        tenacity: 0.75,
        wet: 1.0,
        elongation: 0.13,
        regain: 0.004,
        staple: None,
        floats: false,
        melts: 256.0,
        sunlight: Grade::Good,
        rot: Grade::Excellent,
        wear: Grade::Excellent,
        guide: 165.0,
        note: "strong, low stretch and the same wet or dry; the all round rope fibre",
    },
    Fibre {
        name: "polypropylene",
        aliases: &["pp", "polyprop"],
        origin: Origin::Synthetic,
        density: 910.0,
        tenacity: 0.55,
        wet: 1.0,
        elongation: 0.20,
        regain: 0.0,
        staple: None,
        floats: true,
        melts: 165.0,
        sunlight: Grade::Poor,
        rot: Grade::Excellent,
        wear: Grade::Fair,
        guide: 100.0,
        note: "light, cheap and floats; perishes in sunlight unless stabilised, melts early",
    },
    Fibre {
        name: "polyethylene",
        aliases: &["pe", "polythene"],
        origin: Origin::Synthetic,
        density: 950.0,
        tenacity: 0.45,
        wet: 1.0,
        elongation: 0.20,
        regain: 0.0,
        staple: None,
        floats: true,
        melts: 135.0,
        sunlight: Grade::Fair,
        rot: Grade::Excellent,
        wear: Grade::Fair,
        guide: 85.0,
        note: "slippery monofilament; fishing and lobster pot lines",
    },
    Fibre {
        name: "hmpe",
        aliases: &["dyneema", "spectra", "uhmwpe"],
        origin: Origin::Synthetic,
        density: 975.0,
        tenacity: 3.2,
        wet: 1.0,
        elongation: 0.035,
        regain: 0.0,
        staple: None,
        floats: true,
        melts: 147.0,
        sunlight: Grade::Good,
        rot: Grade::Excellent,
        wear: Grade::Excellent,
        guide: 650.0,
        note: "as strong as steel at a seventh the weight; creeps under a steady load",
    },
    Fibre {
        name: "aramid",
        aliases: &["kevlar", "technora", "twaron"],
        origin: Origin::Synthetic,
        density: 1440.0,
        tenacity: 2.0,
        wet: 0.95,
        elongation: 0.035,
        regain: 0.04,
        staple: None,
        floats: false,
        melts: 450.0,
        sunlight: Grade::Poor,
        rot: Grade::Excellent,
        wear: Grade::Poor,
        guide: 450.0,
        note: "strong and heat proof but cut by its own fibres when bent; keep it out of light",
    },
];

/// Every fibre in the catalogue, natural first.
pub fn all() -> impl Iterator<Item = &'static Fibre> {
    NATURAL.iter().chain(SYNTHETIC)
}

/// A fibre by its name or one of its aliases, in any case. An unknown name is refused with
/// the nearest names the catalogue has, since a misspelt fibre is the usual cause.
pub fn named(name: &str) -> Result<&'static Fibre> {
    let key = name
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();
    if let Some(f) = all().find(|f| f.name == key || f.aliases.contains(&key.as_str())) {
        return Ok(f);
    }
    let mut near: Vec<(usize, &str)> = all()
        .flat_map(|f| std::iter::once(f.name).chain(f.aliases.iter().copied()))
        .map(|n| (distance(&key, n), n))
        .filter(|&(d, n)| d <= 2.max(n.len() / 3))
        .collect();
    near.sort();
    let hint = match near.first() {
        Some((_, n)) => format!(" (did you mean {n}?)"),
        None => String::new(),
    };
    Err(Error::Parse {
        what: "a fibre",
        text: format!("{name}{hint}"),
    })
}

/// The edit distance between two names: letters added, dropped or changed.
pub fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let here = row[j + 1];
            row[j + 1] = if ca == cb {
                prev
            } else {
                1 + prev.min(here).min(row[j])
            };
            prev = here;
        }
    }
    row[b.len()]
}
