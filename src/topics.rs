//! Short explanations of the trade's words and of how the sums treat them, for `explain`.

use crate::error::{Error, Result};

/// A topic: its name, a line to list it by, and the explanation.
pub struct Topic {
    pub name: &'static str,
    pub summary: &'static str,
    pub text: &'static str,
}

const TOPICS: &[Topic] = &[
    Topic {
        name: "lay",
        summary: "how strands wind round a rope, and which way",
        text: "A laid rope is made in stages, each twisted against the one before: yarns are spun Z, \
strands formed S, and the rope laid Z again, which is an ordinary right hand rope. The lay angle is the \
angle the strands make with the rope's axis at their centres; the lay length is how far along the rope \
one strand takes to go once round. A cable is three right hand ropes laid together left handed.",
    },
    Topic {
        name: "hardness",
        summary: "soft, medium and hard lay",
        text: "Hardness is how steeply a rope is laid. Soft lay (about 28 degrees here) is pliable and \
strong for its size but opens up and wears; hard lay (about 37) is firm and keeps out grit and water but \
is stiffer and weaker, since its yarns pull further from the line of the load. Medium lay sits at 32.",
    },
    Topic {
        name: "take-up",
        summary: "why a rope is shorter than its yarn",
        text: "Twisting shortens. Yarns shorten as they are formed into strands, by about half the \
secant of their outer angle and a half; strands shorten again by the secant of the lay angle as they are \
laid. Together a rope comes out about three quarters the length of the yarn drawn out, which is why a \
walk of a thousand feet made the old coil of 120 fathoms.",
    },
    Topic {
        name: "fore-turn",
        summary: "the twist the forming hooks put into each strand",
        text: "At the head of the walk each strand hangs on a forming hook. The turns of the hook before \
laying begins are the fore-turn: the strand's own twist, its turns a metre times its length. The strands \
shorten as they twist, and drag the sledge up the walk.",
    },
    Topic {
        name: "after-turn",
        summary: "giving back the twist the lay takes out",
        text: "Laying turns each strand bodily with the rope, which takes one turn of the strand's own \
twist out for every turn of lay. Either the forming hooks keep turning while the rope is laid (the \
after-turn), or the strands are hardened first with those turns already in them. The sums give the same \
total turns of the forming hooks either way.",
    },
    Topic {
        name: "register-plate",
        summary: "the drilled disc that guides yarns into a strand",
        text: "Yarns come off the bobbins through a register plate drilled with a centre hole and rings \
of holes round it, six, twelve, eighteen and so on outwards, and on through a forming tube that closes \
them into a strand. The plan shares a strand's yarns over the rings in proportion to what each holds, so \
the strand closes up round.",
    },
    Topic {
        name: "tex",
        summary: "yarn counts and the systems they are written in",
        text: "A yarn's count in tex is its weight in grams of a kilometre. Rope yarn is also counted the \
other way round, length for weight: runnage in metres a kilogram or feet a pound, and the spinning mills' \
metric count of metres a gram. Every count can be given in any of these; a finer yarn has the smaller tex.",
    },
    Topic {
        name: "obliquity",
        summary: "why twist costs strength",
        text: "A fibre lying at an angle to the pull gives only part of its strength along the rope: the \
squared cosine of its angle. In a yarn the angle grows from nothing at the centre to the surface angle at \
the rim, and the mean over the section is ln(1 + tan2) over tan2. The strands lose the squared cosine of \
the lay angle, and a cable the same again for its hawsers.",
    },
    Topic {
        name: "slippage",
        summary: "why a staple yarn needs twist to hold",
        text: "Natural fibres are only so long, and hold in a yarn by friction alone, which the twist \
provides. Below a critical surface angle the fibres slip past one another rather than break; above it \
obliquity takes over. Between the two lies the twist that makes a yarn strongest, at a lower angle for \
long fibres in a coarse rope yarn than for short cotton.",
    },
    Topic {
        name: "realisation",
        summary: "why a big rope keeps less of its yarns' strength",
        text: "The yarns in a rope do not all take their share of the load at once. The longer and more \
oblique paths come tight last, and the weakest yarns break first and throw their load on the rest. The \
sums take nine tenths for a small line, falling by a twentieth for every doubling of size beyond 10 mm.",
    },
    Topic {
        name: "torque",
        summary: "why a laid rope spins under a hanging load",
        text: "Under tension each stage's twist tries to come out. The strands, wound round the rope's \
axis, turn it one way; the yarns, round the strands, the other. The strands win, so a three strand rope \
hanging a load unlays itself unless its ends are held: fit a swivel, or use a plaited rope, whose strands \
run half each way.",
    },
    Topic {
        name: "tar",
        summary: "tarring yarn against rot",
        text: "Natural fibre rope for wet work is tarred in the yarn, drawn through hot Stockholm tar. \
Light tarring takes six per cent of the yarn's weight, half tarring ten and full tarring eighteen; the \
heat and the tar's weight cost from seven to twenty per cent of the strength, but a tarred rope outlasts a \
bare one in the weather many times over.",
    },
    Topic {
        name: "splices",
        summary: "eye, short, long and back splices",
        text: "A splice turns a rope's own strands back into it. Natural fibre grips itself and holds with \
three full tucks; smooth synthetics want five and the high modulus fibres six. Each tuck takes about four \
rope diameters of strand. An eye splice keeps nine tenths of a rope's strength, where a knot keeps half \
to two thirds.",
    },
    Topic {
        name: "characteristic",
        summary: "the strength a set of break tests can vouch for",
        text: "A rope's characteristic strength is the mean of its break tests less a tolerance factor \
times their standard deviation: the load below which no more than one rope in twenty falls, with \
nineteen chances in twenty. The factor is large for a few tests and falls towards 1.645 for many, so \
testing more samples earns a higher figure from the same rope.",
    },
    Topic {
        name: "bend",
        summary: "what a pin or sheave costs a rope",
        text: "A rope bent round a pin is stretched on the outside of the bend and slack on the inside, \
so its outer yarns take more than their share and break first. Bent round its own thickness a rope keeps \
about half its strength; the loss falls with the square root of the ratio of pin to rope, so a sheave \
eight times the rope's diameter keeps about eight tenths.",
    },
    Topic {
        name: "wet",
        summary: "why a wet rope draws up short",
        text: "A wet natural fibre swells across but hardly along. The yarn in each turn of each helix \
stays the same length, so when the strands swell each turn must wind round a bigger radius and gets \
shorter. The rope shortens by several per cent and its lay steepens; a taut rope left out in the rain \
pulls on whatever it is made fast to. Polyester does not swell at all and nylon very little.",
    },
    Topic {
        name: "grommet",
        summary: "an endless ring laid from one strand",
        text: "A grommet is laid from a single strand unlaid from the rope, laid back round itself three \
times in its old lay so the ring has three strands everywhere. The ends are halved and tucked. It holds \
as two parts of the rope, less what the join costs, and wants a ring at least three rope diameters inside \
to lay up fair.",
    },
    Topic {
        name: "top",
        summary: "the grooved cone that lays the strands",
        text: "The top is a cone of hard wood with a groove for each strand, set between the strands at \
the sledge. As the laying hook turns, the strands close into rope behind it and push it up the walk, one \
lay for each turn. The sledge is weighted so its drag keeps the strands taut, about a fiftieth of the \
rope's strength.",
    },
    Topic {
        name: "spinning",
        summary: "spinning rope yarn by walking backwards",
        text: "A hand spinner wraps dressed fibre round the waist, hooks a few fibres to a whirl on the \
wheel and walks backwards down the walk paying out fibre while the wheel is turned. The twist in each \
metre is the whirl's turns for each metre walked, so pace and wheel keep step; walking back up for the \
next yarn takes as long again.",
    },
    Topic {
        name: "discard",
        summary: "when a rope in service is cut up",
        text: "A rope is cut up when rot is found in a natural fibre or heat glazing in a synthetic, when \
more than a tenth of its diameter is worn away, when what is left of its strength falls below six tenths \
of new, or when it no longer carries its working load by the factor its use asks. It is watched from \
three quarters of its strength, or half the wear limit.",
    },
];

/// Every topic, in order.
pub fn all() -> &'static [Topic] {
    TOPICS
}

/// A topic by name, or by the start of its name when only one fits.
pub fn find(name: &str) -> Result<&'static Topic> {
    let key = name.trim().to_ascii_lowercase().replace(' ', "-");
    if let Some(t) = TOPICS.iter().find(|t| t.name == key) {
        return Ok(t);
    }
    let starts: Vec<&Topic> = TOPICS.iter().filter(|t| t.name.starts_with(&key)).collect();
    match starts.as_slice() {
        [one] => Ok(one),
        _ => Err(Error::Parse {
            what: "a topic (run explain alone for the list)",
            text: name.to_string(),
        }),
    }
}

/// Wrap text at a width, breaking between words.
pub fn wrap(text: &str, width: usize) -> String {
    let mut out = String::new();
    let mut line = 0;
    for word in text.split_whitespace() {
        if line > 0 && line + 1 + word.len() > width {
            out.push('\n');
            line = 0;
        } else if line > 0 {
            out.push(' ');
            line += 1;
        }
        out.push_str(word);
        line += word.len();
    }
    out.push('\n');
    out
}

/// The topics whose summary or text mention a word, in order, with the sentence that does.
pub fn search(word: &str) -> Vec<(&'static Topic, String)> {
    let key = word.trim().to_ascii_lowercase();
    if key.is_empty() {
        return Vec::new();
    }
    TOPICS
        .iter()
        .filter_map(|t| {
            let text = format!("{}. {}", t.summary, t.text);
            let sentence = text
                .split(". ")
                .find(|s| s.to_ascii_lowercase().contains(&key))?
                .trim()
                .trim_end_matches('.')
                .to_string();
            Some((t, sentence))
        })
        .collect()
}
