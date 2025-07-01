//! The command line: parse the arguments, run one command, write to the given output.
//!
//! Exit codes: 0 for an answer, 2 for an error, 3 when a check found something to look at.

use std::io::Write;

use clap::{Parser, Subcommand};

mod basics;
mod books;
mod fibres;
mod finishing;
mod holding;
mod making;

use basics::*;
use books::*;
use fibres::*;
use finishing::*;
use holding::*;
use making::*;

use crate::construction::{Construction, Kind};
use crate::design::{self, Design, Hardness, Spec};
use crate::error::{Error, Result};
use crate::fibre::{self, Fibre, Origin};
use crate::table::{self, Table};
use crate::units::{self, Dimension, System};
use crate::yarn::{self as spun, Yarn};

#[derive(Parser, Debug)]
#[command(
    name = "strandwright",
    version,
    about = "Rope making calculations for a ropewalk"
)]
struct Cli {
    /// Report in inches round, fathoms, pounds and pounds force rather than metric units
    #[arg(long, global = true)]
    imperial: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Summarise an order book: the ropery, its stock and its orders
    Info {
        /// The order book, a TOML file
        book: std::path::PathBuf,
        /// Print the book and every order's design as JSON
        #[arg(long)]
        json: bool,
    },
    /// Plan the walk: the runs each order's ropes are laid in, and the fibre the book needs
    Plan {
        /// The order book, a TOML file
        book: std::path::PathBuf,
        /// Also write the runs to this CSV file, lengths in metres
        #[arg(long)]
        csv: Option<std::path::PathBuf>,
        /// Also draw the runs along the walk to this SVG file
        #[arg(long)]
        svg: Option<std::path::PathBuf>,
        /// Print the plan as JSON instead
        #[arg(long)]
        json: bool,
    },
    /// When each run is spun, laid and finished, and which orders will be late
    Schedule {
        /// The order book, a TOML file
        book: std::path::PathBuf,
        /// Start on this day rather than the book's start, as 2025-05-05
        #[arg(long)]
        from: Option<String>,
        /// Also write the schedule to this CSV file, hours as numbers
        #[arg(long)]
        csv: Option<std::path::PathBuf>,
        /// Also draw the schedule to this SVG file
        #[arg(long)]
        svg: Option<std::path::PathBuf>,
        /// Print the schedule as JSON instead
        #[arg(long)]
        json: bool,
    },
    /// What each order costs to make and what to charge for it
    Cost {
        /// The order book, a TOML file
        book: std::path::PathBuf,
    },
    /// Check an order book for anything that cannot be made as ordered; exits 3 on a finding
    Check {
        /// The order book, a TOML file
        book: std::path::PathBuf,
    },
    /// What a record of break tests shows of a rope's strength; exits 3 when it falls short
    Breaks {
        /// The test record, a CSV file
        record: std::path::PathBuf,
        /// A minimum breaking force to judge the record against
        #[arg(long)]
        minimum: Option<String>,
        /// The fibre of the rope tested, to judge it against its own figure
        #[arg(long, requires = "size", conflicts_with = "minimum")]
        fibre: Option<String>,
        /// The size of the rope tested
        #[arg(long)]
        size: Option<String>,
        /// hawser, shroud or cable
        #[arg(long, default_value = "hawser")]
        kind: String,
        /// Draw a Weibull plot of the free breaks to this SVG file
        #[arg(long)]
        svg: Option<std::path::PathBuf>,
        /// Compare with a second record: a new batch against an old, say
        #[arg(long)]
        against: Option<std::path::PathBuf>,
    },
    /// The ropes in service and their inspections: fit, to watch, or to cut up; exits 3 when
    /// one should be cut up
    Log {
        /// The rope log, a TOML file
        log: std::path::PathBuf,
        /// Assess on this day rather than each rope's last inspection, as 2025-06-01
        #[arg(long)]
        on: Option<String>,
        /// One rope in full, with its inspections
        #[arg(long)]
        rope: Option<String>,
        /// Only the ropes due for inspection by this day; exits 3 when one is overdue on it
        #[arg(long, conflicts_with = "rope")]
        due: Option<String>,
        /// Record an inspection of --rope made on this day, writing it into the log
        #[arg(long, requires = "rope")]
        add: Option<String>,
        /// The share of the diameter worn away, as 8%, for --add
        #[arg(long, requires = "add")]
        wear: Option<String>,
        /// Yarns broken in the worst lay, for --add
        #[arg(long, requires = "add", default_value_t = 0)]
        broken: usize,
        /// Rot found, for --add
        #[arg(long, requires = "add")]
        rot: bool,
        /// Glazed by heat, for --add
        #[arg(long, requires = "add")]
        glazed: bool,
        /// A note, for --add
        #[arg(long, requires = "add", default_value = "")]
        note: String,
    },
    /// Write a report on an order book in Markdown
    Report {
        /// The order book, a TOML file
        book: std::path::PathBuf,
        /// Write it to this file rather than the screen
        #[arg(long)]
        output: Option<std::path::PathBuf>,
        /// Draw each order's cross section into this directory and link it
        #[arg(long)]
        drawings: Option<std::path::PathBuf>,
    },
    /// Explain a word of the trade and how the sums treat it; the list of topics when alone
    Explain {
        /// The topic, as lay or fore-turn
        topic: Option<String>,
    },
    /// Write a starting order book for a ropery, with a note on every field
    New {
        /// The ropery's name
        #[arg(long)]
        name: String,
        /// The walk's length
        #[arg(long, default_value = "300 m")]
        walk: String,
        /// The fibre of the first stock line and order
        #[arg(long, default_value = "manila")]
        fibre: String,
        /// The currency prices are in
        #[arg(long, default_value = "GBP")]
        currency: String,
        /// Write it to this file rather than the screen
        #[arg(long)]
        output: Option<std::path::PathBuf>,
    },
    /// List a catalogue: constructions, hardness, uses, splices, tar, sizes or units
    List {
        /// The catalogue; the lists there are when left out
        what: Option<String>,
    },
    /// A worked example of every command, to copy
    Examples,
    /// Which fibre an unknown rope is likely to be, from its size and weight
    Identify {
        /// The rope's size
        #[arg(long)]
        size: String,
        /// Its weight for a length, as 30 kg/100m or 0.5 lb/fathom
        #[arg(long)]
        weight: String,
        /// A piece floats in water
        #[arg(long, conflicts_with = "sinks")]
        floats: bool,
        /// A piece sinks in water
        #[arg(long)]
        sinks: bool,
        /// hawser, shroud or cable
        #[arg(long, default_value = "hawser")]
        kind: String,
    },
    /// A rope's size from the weight of a length of it, or the length in a weight of rope
    Weigh {
        /// The fibre
        #[arg(long)]
        fibre: String,
        /// The weight
        #[arg(long)]
        mass: String,
        /// The length that weighed it, to find the size
        #[arg(long, conflicts_with = "size")]
        length: Option<String>,
        /// The rope's size, to find the length
        #[arg(long)]
        size: Option<String>,
        /// hawser, shroud or cable
        #[arg(long, default_value = "hawser")]
        kind: String,
        /// soft, medium or hard
        #[arg(long, default_value = "medium")]
        hardness: String,
    },
    /// Set up a new rope to match an old one's size and lay, as for a restoration
    Match {
        #[command(flatten)]
        rope: RopeArgs,
        /// The old rope's lay length, one turn of a strand
        #[arg(long = "old-lay")]
        old_lay: String,
    },
    /// Price a rope at once from a ropery's book, without adding it to the book
    Quote {
        /// The order book whose ropery, rates and stock to use
        book: std::path::PathBuf,
        #[command(flatten)]
        rope: RopeArgs,
        /// Each rope's finished length
        #[arg(long)]
        length: String,
        /// Ropes of that length
        #[arg(long, default_value_t = 1)]
        count: usize,
        /// The splices at the ends, as eye,back
        #[arg(long)]
        ends: Option<String>,
        /// An eye's inside length
        #[arg(long)]
        eye: Option<String>,
        /// light, half or full
        #[arg(long)]
        tarred: Option<String>,
    },
    /// How much a rope draws up and swells when it is soaked
    Wet {
        #[command(flatten)]
        rope: RopeArgs,
        /// The length of rope
        #[arg(long, default_value = "10 m")]
        length: String,
    },
    /// The laying top and the sledge: groove sizes, the top's pace and the sledge's load
    Top {
        #[command(flatten)]
        rope: RopeArgs,
        /// The laying hook's speed
        #[arg(long, default_value = "40 rpm")]
        laying: String,
        /// The walk the top runs up
        #[arg(long, default_value = "300 m")]
        walk: String,
    },
    /// Spinning a rope yarn by hand on the walk or on a frame: the wheel's speed and the yarn an hour
    Spin {
        /// The fibre
        #[arg(long)]
        fibre: String,
        /// The yarn's count
        #[arg(long)]
        count: String,
        /// The spinner's pace walking backwards
        #[arg(long, default_value = "0.8 m/s")]
        pace: String,
        /// Turns of the whirl for each turn of the wheel
        #[arg(long, default_value_t = 40.0)]
        ratio: f64,
        /// A frame's delivery speed, for comparison
        #[arg(long, default_value = "30 m/min")]
        delivery: String,
        /// Yarns a rope needs, with --walk, for the hours to spin them
        #[arg(long, requires = "walk")]
        yarns: Option<usize>,
        /// The length each yarn is spun to
        #[arg(long)]
        walk: Option<String>,
    },
    /// The worming, parcelling and serving a length takes, and the twine for a whipping
    Serve {
        #[command(flatten)]
        rope: RopeArgs,
        /// The length to serve
        #[arg(long)]
        length: String,
        /// The parcelling strip's width
        #[arg(long, default_value = "50 mm")]
        strip: String,
        /// The marline's diameter
        #[arg(long, default_value = "3 mm")]
        marline: String,
        /// The whipping twine's diameter
        #[arg(long, default_value = "1.5 mm")]
        twine: String,
    },
    /// The strand and rope a grommet takes, and what the ring will hold
    Grommet {
        #[command(flatten)]
        rope: RopeArgs,
        /// The ring's inside diameter
        #[arg(long)]
        inside: String,
    },
    /// Convert a quantity into another unit, as in: convert "120 fathom" m; or into every unit
    /// of its kind with: convert "3600 dtex" all
    Convert {
        /// The quantity with its unit
        quantity: String,
        /// The unit to express it in, or "all"
        unit: String,
    },
    /// Show a quantity in the units a report uses, for every kind it could be
    Show {
        /// The quantity with its unit
        quantity: String,
    },
    /// List the rope fibres with their strength, stretch and how they stand up to weather
    Fibres {
        /// Order by: name, strength, stretch, density or weight for strength
        #[arg(long, default_value = "catalogue")]
        sort: String,
        /// Only the natural or only the synthetic fibres
        #[arg(long)]
        only: Option<String>,
    },
    /// Everything the catalogue knows about one fibre
    Fibre {
        /// The fibre, by name or another name it goes by
        name: String,
    },
    /// A yarn's size, twist angle and strength, and the twist that makes it strongest
    Yarn(YarnArgs),
    /// Read an existing rope's lay angle and hardness from its size and lay length
    Measure {
        /// The rope's size: 24 mm, or 3 in circ
        #[arg(long)]
        size: String,
        /// Length of one lay, as 72 mm
        #[arg(long, conflicts_with = "lays")]
        lay: Option<String>,
        /// Lays counted over a length, with --over
        #[arg(long, requires = "over")]
        lays: Option<f64>,
        /// The length the lays were counted over, as 1 m
        #[arg(long)]
        over: Option<String>,
        /// Strands in the rope
        #[arg(long, default_value_t = 3)]
        strands: usize,
    },
    /// Set up a rope for an order: yarns, twists and lay, and what the rope will weigh
    Design {
        #[command(flatten)]
        rope: RopeArgs,
        /// Print the design as JSON
        #[arg(long, conflicts_with = "compare")]
        json: bool,
        /// Set the order out at every hardness, or in every construction, side by side
        #[arg(long, value_parser = ["hardness", "kind"])]
        compare: Option<String>,
    },
    /// The rope a walk makes, or the walk a rope needs, and the yarn and fibre it takes
    Walk {
        #[command(flatten)]
        rope: RopeArgs,
        /// The walk's length, to see what rope it makes
        #[arg(long, conflicts_with = "length")]
        walk: Option<String>,
        /// The finished rope wanted, to see the walk and yarn it needs
        #[arg(long)]
        length: Option<String>,
        /// Yarn lost at each end round the hooks and in the whipping
        #[arg(long, default_value = "1 fathom")]
        waste: String,
    },
    /// The turns of the forming and laying hooks, the sledge's travel and the time it takes
    Hooks(HooksArgs),
    /// What a rope will hold: built up from its yarns, against the tables, and at work
    Strength(StrengthArgs),
    /// List the knots and splices with the strength they keep, and the factor for each use
    Knots,
    /// How far a rope stretches under load, what it stores, and the force of a caught fall
    Stretch(StretchArgs),
    /// The tucks and rope a splice takes, and the length to cut for a finished rope
    Splice(SpliceArgs),
    /// The coil a length of rope makes, and what it weighs
    Coil {
        #[command(flatten)]
        rope: RopeArgs,
        /// The length to coil
        #[arg(long, default_value = "120 fathom")]
        length: String,
        /// The former it is wound round
        #[arg(long, default_value = "400 mm")]
        former: String,
        /// How high the coil is wound
        #[arg(long, default_value = "500 mm")]
        height: String,
        /// Draw the coil from above to this SVG file
        #[arg(long)]
        svg: Option<std::path::PathBuf>,
    },
    /// What a reel holds of a rope, layer by layer, and how a length lies on it
    Reel {
        #[command(flatten)]
        rope: RopeArgs,
        /// The flanges' diameter
        #[arg(long)]
        flange: String,
        /// The barrel's diameter
        #[arg(long)]
        barrel: String,
        /// The width between the flanges
        #[arg(long)]
        width: String,
        /// A length to wind on, to see whether it fits
        #[arg(long)]
        length: Option<String>,
    },
    /// The tar a length of rope's yarn takes, the kettle time and what it costs in strength
    Tar {
        #[command(flatten)]
        rope: RopeArgs,
        /// The finished rope to tar the yarn for
        #[arg(long)]
        length: String,
        /// light, half or full
        #[arg(long, default_value = "half")]
        level: String,
        /// How fast the yarn draws through the kettle
        #[arg(long, default_value = "20 m/min")]
        draw: String,
        /// Ends drawn through together
        #[arg(long, default_value_t = 6)]
        ends: usize,
    },
    /// A braided or plaited rope's lay, picks, weight and strength, beside a laid rope's
    Braid {
        /// The fibre
        #[arg(long)]
        fibre: String,
        /// The size
        #[arg(long)]
        size: String,
        /// 8, 12 or 16 strands
        #[arg(long, default_value_t = 12)]
        strands: usize,
        /// The braid angle, degrees
        #[arg(long, default_value = "20")]
        angle: String,
    },
    /// Every fibre side by side: at one size, or the size each needs for a working load
    Compare {
        /// The size to compare at
        #[arg(long, conflicts_with = "load")]
        size: Option<String>,
        /// A working load, to compare the size each fibre needs
        #[arg(long)]
        load: Option<String>,
        /// What the rope is for
        #[arg(long = "use", default_value = "static")]
        use_: String,
        /// hawser, shroud or cable
        #[arg(long, default_value = "hawser")]
        kind: String,
    },
    /// Draw a rope: its cross section or its register plate, to an SVG file
    Draw {
        #[command(flatten)]
        rope: RopeArgs,
        /// section, side or plate
        #[arg(long, default_value = "section")]
        view: String,
        /// Lays to show in a side view
        #[arg(long, default_value_t = 3.0)]
        lays: f64,
        /// The SVG file to write
        #[arg(long)]
        svg: std::path::PathBuf,
    },
    /// The smallest stock rope that carries a working load
    Size {
        /// The fibre
        #[arg(long)]
        fibre: String,
        /// The load the rope must carry at work
        #[arg(long)]
        load: String,
        /// What the rope is for
        #[arg(long = "use", default_value = "static")]
        use_: String,
        /// The knot or splice the load comes through
        #[arg(long)]
        end: Option<String>,
        /// hawser, shroud or cable
        #[arg(long, default_value = "hawser")]
        kind: String,
        /// soft, medium or hard
        #[arg(long, default_value = "medium")]
        hardness: String,
    },
}

/// The arguments that order a rope, shared by every command that works on one.
#[derive(clap::Args, Debug, Clone)]
struct RopeArgs {
    /// The fibre
    #[arg(long)]
    fibre: String,
    /// The finished size: 24 mm, or 3 in circ
    #[arg(long)]
    size: String,
    /// hawser (three strand), shroud (four round a heart) or cable (three hawsers)
    #[arg(long, default_value = "hawser")]
    kind: String,
    /// soft, medium or hard
    #[arg(long, default_value = "medium")]
    hardness: String,
    /// The yarn count to spin; the usual count for the size when not given
    #[arg(long)]
    yarn: Option<String>,
    /// Yarns in each strand, when the plate is already drilled; sets the yarn count to suit
    #[arg(long, conflicts_with = "yarn")]
    yarns: Option<usize>,
    /// The hand of the finished rope: right (Z) or left (S); the usual hand when not given
    #[arg(long)]
    lay: Option<String>,
    /// The strands' angle in the rope, degrees, in place of the hardness's
    #[arg(long)]
    lay_angle: Option<String>,
    /// The yarns' angle at the strand's surface, degrees, in place of the hardness's
    #[arg(long)]
    strand_angle: Option<String>,
}

impl RopeArgs {
    /// The order these arguments describe.
    fn spec(&self) -> Result<Spec> {
        let kind = Kind::parse(&self.kind)?;
        let mut spec = Spec::new(kind, fibre::named(&self.fibre)?, units::size(&self.size)?)?;
        spec.hardness = Hardness::parse(&self.hardness)?;
        if let Some(y) = &self.yarn {
            spec.yarn_tex = Some(units::tex(y)?);
        }
        if let Some(h) = &self.lay {
            spec.construction = Construction {
                kind,
                lay: spun::Hand::parse(h)?,
            };
        }
        spec.lay_angle = self.lay_angle.as_deref().map(units::degrees).transpose()?;
        spec.strand_angle = self
            .strand_angle
            .as_deref()
            .map(units::degrees)
            .transpose()?;
        if let Some(n) = self.yarns {
            spec.yarn_tex = Some(design::yarn_tex_for(&spec, n)?);
        }
        Ok(spec)
    }

    /// The rope designed for this order.
    fn design(&self) -> Result<Design> {
        design::design(&self.spec()?)
    }
}

/// A worked example of every command, by the command's name. The examples run from the
/// crate's root, read the files in `examples/` and write drawings into `drawings/`.
pub const EXAMPLES: &[(&str, &str)] = &[
    ("info", "info examples/brackenholme.toml"),
    ("plan", "plan examples/brackenholme.toml"),
    ("schedule", "schedule examples/brackenholme.toml"),
    ("cost", "cost examples/saltcote.toml"),
    ("check", "check examples/brackenholme.toml"),
    ("breaks", "breaks examples/brackenholme-breaks.csv --fibre manila --size \"24 mm\""),
    ("log", "log examples/brackenholme-log.toml"),
    ("report", "report examples/saltcote.toml"),
    ("convert", "convert \"120 fathom\" m"),
    ("show", "show \"3 in circ\""),
    ("fibres", "fibres --sort strength"),
    ("fibre", "fibre manila"),
    ("yarn", "yarn --fibre hemp --count \"300 ft/lb\" --curve"),
    ("measure", "measure --size \"3 in circ\" --lays 10 --over \"28 in\""),
    ("design", "design --fibre manila --size \"24 mm\""),
    ("walk", "walk --fibre hemp --size \"24 mm\" --walk \"1000 ft\""),
    ("hooks", "hooks --fibre manila --size \"24 mm\" --length \"120 fathom\""),
    ("strength", "strength --fibre manila --size \"24 mm\" --end \"eye splice\" --use lifting"),
    ("knots", "knots"),
    ("stretch", "stretch --fibre nylon --size \"16 mm\" --length \"20 m\" --drop \"80 kg\" --fall \"2 m\""),
    ("splice", "splice --fibre manila --size \"24 mm\" --ends eye,back --eye \"300 mm\" --finished \"10 m\""),
    ("coil", "coil --fibre manila --size \"24 mm\""),
    ("reel", "reel --fibre polyester --size \"16 mm\" --flange \"1 m\" --barrel \"400 mm\" --width \"600 mm\""),
    ("tar", "tar --fibre hemp --size \"20 mm\" --length \"60 m\" --level full"),
    ("braid", "braid --fibre polyester --size \"24 mm\" --strands 8"),
    ("compare", "compare --size \"24 mm\""),
    ("draw", "draw --fibre manila --size \"24 mm\" --view side --svg drawings/side.svg"),
    ("size", "size --fibre manila --load \"5 kN\" --use lifting --end \"eye splice\""),
    ("explain", "explain after-turn"),
    ("list", "list splices"),
    ("new", "new --name \"Lower Walk\" --walk \"250 m\""),
    ("examples", "examples"),
    ("identify", "identify --size \"20 mm\" --weight \"27 kg/100m\" --sinks"),
    ("weigh", "weigh --fibre manila --mass \"84 kg\" --length \"120 fathom\""),
    ("match", "match --fibre hemp --size \"3 in circ\" --old-lay \"2.4 in\""),
    ("quote", "quote examples/brackenholme.toml --fibre hemp --size \"20 mm\" --length \"30 m\" --count 2 --ends eye,back --eye \"300 mm\" --tarred half"),
    ("wet", "wet --fibre manila --size \"24 mm\" --length \"20 m\""),
    ("top", "top --fibre manila --size \"24 mm\" --laying \"30 rpm\""),
    ("spin", "spin --fibre hemp --count \"300 ft/lb\" --yarns 84 --walk \"300 m\""),
    ("serve", "serve --fibre hemp --size \"24 mm\" --length \"2 m\""),
    ("grommet", "grommet --fibre manila --size \"16 mm\" --inside \"200 mm\""),
];

/// Split an example into its words, honouring double quotes.
pub fn words(example: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut word = String::new();
    let mut quoted = false;
    let mut any = false;
    for c in example.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            ' ' if !quoted => {
                if any {
                    out.push(std::mem::take(&mut word));
                    any = false;
                }
            }
            _ => {
                word.push(c);
                any = true;
            }
        }
    }
    if any {
        out.push(word);
    }
    out
}

/// The names of every command, as the parser knows them.
pub fn command_names() -> Vec<String> {
    use clap::CommandFactory;
    Cli::command()
        .get_subcommands()
        .map(|c| c.get_name().to_string())
        .collect()
}

/// Print a JSON value, pretty, with a closing newline.
fn print_json(v: &serde_json::Value, out: &mut dyn Write) -> Result<u8> {
    let text = serde_json::to_string_pretty(v).expect("a JSON value prints");
    write_out(out, &format!("{text}\n"))?;
    Ok(0)
}

/// Write text to the output, turning a failed write into an error.
pub(crate) fn write_out(out: &mut dyn Write, text: &str) -> Result<()> {
    out.write_all(text.as_bytes())
        .map_err(|e| Error::io("standard output", e))
}

/// A number to six significant figures without trailing zeros, for conversions.
pub fn pretty(value: f64) -> String {
    if value == 0.0 || !value.is_finite() {
        return format!("{value}");
    }
    let magnitude = value.abs().log10().floor() as i32;
    if !(-4..=9).contains(&magnitude) {
        return format!("{value:.5e}");
    }
    let decimals = (5 - magnitude).max(0) as usize;
    let s = format!("{value:.decimals$}");
    let s = if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    };
    if s == "-0" {
        "0".to_string()
    } else {
        s
    }
}

fn yes_no(b: bool) -> String {
    if b { "yes" } else { "no" }.to_string()
}

fn percent(fraction: f64, decimals: usize) -> String {
    format!("{}%", units::fixed(fraction * 100.0, decimals))
}

fn degrees_text(radians: f64) -> String {
    format!("{} deg", units::fixed(radians.to_degrees(), 1))
}

/// A name with "a" or "an" before it, as English wants.
pub fn with_article(name: &str) -> String {
    let an = name.starts_with(['a', 'e', 'i', 'o', 'u']);
    format!("{} {name}", if an { "an" } else { "a" })
}

/// Run the command line given its arguments, program name first. Returns the exit code for
/// an answer; an error is returned for `main` to print, and exits 2.
pub fn run(args: &[String], out: &mut dyn Write) -> Result<u8> {
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(e) => {
            use clap::error::ErrorKind;
            let text = e.render().to_string();
            return match e.kind() {
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
                    write_out(out, &text)?;
                    Ok(0)
                }
                _ => Err(Error::Parse {
                    what: "the command line",
                    text: text.trim_end().to_string(),
                }),
            };
        }
    };
    let sys = if cli.imperial {
        System::Imperial
    } else {
        System::Metric
    };
    match cli.command {
        Command::Info { book, json: true } => {
            let v = crate::json::book(&crate::book::read(&book)?)?;
            write_out(
                out,
                &format!(
                    "{}\n",
                    serde_json::to_string_pretty(&v).expect("a JSON value prints")
                ),
            )?;
            Ok(0)
        }
        Command::Info { book, json: false } => info_command(&book, cli.imperial, out),
        Command::Plan {
            book, json: true, ..
        } => {
            let v = crate::json::plan(&crate::book::read(&book)?)?;
            print_json(&v, out)
        }
        Command::Schedule {
            book,
            from,
            json: true,
            ..
        } => {
            let from = from.as_deref().map(crate::date::Date::parse).transpose()?;
            let v = crate::json::schedule(&crate::book::read(&book)?, from)?;
            print_json(&v, out)
        }
        Command::Plan { book, csv, svg, .. } => {
            plan_command(&book, (csv.as_deref(), svg.as_deref()), cli.imperial, out)
        }
        Command::Check { book } => check_command(&book, cli.imperial, out),
        Command::Report {
            book,
            output,
            drawings,
        } => report_command(
            &book,
            (output.as_deref(), drawings.as_deref()),
            cli.imperial,
            out,
        ),
        Command::Log {
            log,
            add: Some(date),
            rope: Some(id),
            wear,
            broken,
            rot,
            glazed,
            note,
            ..
        } => {
            let wear = match wear {
                Some(w) => crate::error::fraction("a wear", units::percent(&w)?)?,
                None => 0.0,
            };
            let i = crate::log::Inspection {
                date: crate::date::Date::parse(&date)?,
                wear,
                broken,
                rot,
                glazed,
                note,
            };
            let text = std::fs::read_to_string(&log).map_err(|e| Error::io(&log, e))?;
            let new = crate::log::add_inspection(&text, &id, &i).map_err(|e| Error::io(&log, e))?;
            std::fs::write(&log, new).map_err(|e| Error::io(&log, e))?;
            write_out(
                out,
                &format!(
                    "inspection of {id} on {} written to {}\n",
                    i.date,
                    log.display()
                ),
            )?;
            log_command(&log, None, Some(&id), sys, out)
        }
        Command::Log {
            log, on, rope, due, ..
        } => match due {
            Some(d) => due_command(&log, &d, out),
            None => log_command(&log, on.as_deref(), rope.as_deref(), sys, out),
        },
        Command::Breaks {
            record,
            against: Some(other),
            ..
        } => compare_breaks(&record, &other, sys, out),
        Command::Breaks {
            record,
            minimum,
            fibre,
            size,
            kind,
            svg,
            ..
        } => {
            let rope = match (fibre, size) {
                (Some(fibre), Some(size)) => Some(RopeArgs {
                    fibre,
                    size,
                    kind,
                    hardness: "medium".to_string(),
                    yarn: None,
                    yarns: None,
                    lay: None,
                    lay_angle: None,
                    strand_angle: None,
                }),
                _ => None,
            };
            breaks_command(
                &record,
                minimum.as_deref(),
                rope.as_ref(),
                svg.as_deref(),
                sys,
                out,
            )
        }
        Command::Cost { book } => cost_command(&book, cli.imperial, out),
        Command::Schedule {
            book,
            from,
            csv,
            svg,
            ..
        } => {
            let files = (csv.as_deref(), svg.as_deref());
            schedule_command(&book, from.as_deref(), files, cli.imperial, out)
        }
        Command::Explain { topic } => explain_command(topic.as_deref(), out),
        Command::Identify {
            size,
            weight,
            floats,
            sinks,
            kind,
        } => {
            let float = match (floats, sinks) {
                (true, _) => Some(true),
                (_, true) => Some(false),
                _ => None,
            };
            identify_command(&size, &weight, float, &kind, sys, out)
        }
        Command::Weigh {
            fibre,
            mass,
            length,
            size,
            kind,
            hardness,
        } => weigh_command(
            &fibre,
            &mass,
            length.as_deref(),
            size.as_deref(),
            &kind,
            &hardness,
            sys,
            out,
        ),
        Command::Match { rope, old_lay } => match_command(&rope, &old_lay, sys, out),
        Command::Quote {
            book,
            rope,
            length,
            count,
            ends,
            eye,
            tarred,
        } => {
            let q = QuoteFor {
                length: &length,
                count,
                ends: ends.as_deref(),
                eye: eye.as_deref(),
                tarred: tarred.as_deref(),
            };
            quote_command(&book, &rope, &q, cli.imperial, out)
        }
        Command::Wet { rope, length } => wet_command(&rope, &length, sys, out),
        Command::Top { rope, laying, walk } => top_command(&rope, &laying, &walk, sys, out),
        Command::Spin {
            fibre,
            count,
            pace,
            ratio,
            delivery,
            yarns,
            walk,
        } => spin_command(
            &fibre,
            &count,
            &pace,
            ratio,
            &delivery,
            yarns,
            walk.as_deref(),
            sys,
            out,
        ),
        Command::Serve {
            rope,
            length,
            strip,
            marline,
            twine,
        } => serve_command(&rope, &length, &strip, &marline, &twine, sys, out),
        Command::Grommet { rope, inside } => grommet_command(&rope, &inside, sys, out),
        Command::Examples => {
            let mut t = Table::new(&["command", "example"]).text_columns(&[1]);
            for (name, args) in EXAMPLES {
                t.row(vec![name.to_string(), format!("strandwright {args}")]);
            }
            write_out(out, &t.render())?;
            Ok(0)
        }
        Command::List { what } => list_command(what.as_deref(), sys, out),
        Command::New {
            name,
            walk,
            fibre,
            currency,
            output,
        } => new_command(&name, &walk, &fibre, &currency, output.as_deref(), sys, out),
        Command::Convert { quantity, unit } => convert_command(&quantity, &unit, out),
        Command::Show { quantity } => show_command(&quantity, sys, out),
        Command::Fibres { sort, only } => fibres_command(&sort, only.as_deref(), out),
        Command::Fibre { name } => fibre_command(&name, out),
        Command::Yarn(a) => yarn_command(&a, sys, out),
        Command::Measure {
            size,
            lay,
            lays,
            over,
            strands,
        } => {
            let count = lays.zip(over.as_deref());
            measure_command(&size, lay.as_deref(), count, strands, sys, out)
        }
        Command::Design {
            rope,
            compare: Some(what),
            ..
        } => compare_designs(&rope, &what, sys, out),
        Command::Design {
            rope, json: true, ..
        } => {
            let v = crate::json::design(&rope.design()?)?;
            write_out(
                out,
                &format!(
                    "{}\n",
                    serde_json::to_string_pretty(&v).expect("a JSON value prints")
                ),
            )?;
            Ok(0)
        }
        Command::Design { rope, .. } => design_command(&rope, sys, out),
        Command::Walk {
            rope,
            walk,
            length,
            waste,
        } => walk_command(&rope, walk.as_deref(), length.as_deref(), &waste, sys, out),
        Command::Hooks(a) => hooks_command(&a, sys, out),
        Command::Strength(a) => strength_command(&a, sys, out),
        Command::Knots => knots_command(out),
        Command::Stretch(a) => stretch_command(&a, sys, out),
        Command::Splice(a) => splice_command(&a, sys, out),
        Command::Draw {
            rope,
            view,
            lays,
            svg,
        } => draw_command(&rope, &view, lays, &svg, sys, out),
        Command::Compare {
            size,
            load,
            use_,
            kind,
        } => compare_command(size.as_deref(), load.as_deref(), &use_, &kind, sys, out),
        Command::Braid {
            fibre,
            size,
            strands,
            angle,
        } => braid_command(&fibre, &size, strands, &angle, sys, out),
        Command::Tar {
            rope,
            length,
            level,
            draw,
            ends,
        } => tar_command(&rope, &length, &level, &draw, ends, sys, out),
        Command::Coil {
            rope,
            length,
            former,
            height,
            svg,
        } => {
            let code = coil_command(&rope, &length, &former, &height, sys, out)?;
            if let Some(p) = svg {
                let d = rope.design()?;
                let c = crate::winding::coil(
                    units::read_positive(Dimension::Length, &length)?,
                    d.geometry.diameter,
                    units::read_positive(Dimension::Length, &former)?,
                    units::read_positive(Dimension::Length, &height)?,
                )?;
                let title = format!(
                    "{} of {}",
                    sys.show(Dimension::Length, c.length),
                    sys.size(d.geometry.diameter)
                );
                crate::svg::save(&p, &crate::drawings::coil(&c, d.geometry.diameter, &title))?;
            }
            Ok(code)
        }
        Command::Reel {
            rope,
            flange,
            barrel,
            width,
            length,
        } => reel_command(&rope, &flange, &barrel, &width, length.as_deref(), sys, out),
        Command::Size {
            fibre,
            load,
            use_,
            end,
            kind,
            hardness,
        } => size_command(
            &fibre,
            &load,
            &use_,
            end.as_deref(),
            &kind,
            &hardness,
            sys,
            out,
        ),
    }
}
