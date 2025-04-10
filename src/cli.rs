//! The command line: parse the arguments, run one command, write to the given output.
//!
//! Exit codes: 0 for an answer, 2 for an error, 3 when a check found something to look at.

use std::io::Write;

use clap::{Parser, Subcommand};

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
    Design(RopeArgs),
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

#[derive(clap::Args, Debug)]
struct SpliceArgs {
    #[command(flatten)]
    rope: RopeArgs,
    /// The splice at each end, as "eye" or "eye,back": eye, short, long or back
    #[arg(long, default_value = "eye")]
    ends: String,
    /// The inside length of an eye
    #[arg(long, conflicts_with = "thimble")]
    eye: Option<String>,
    /// The thimble or pin an eye goes round, by its diameter
    #[arg(long)]
    thimble: Option<String>,
    /// The finished length wanted, to give the length to cut
    #[arg(long)]
    finished: Option<String>,
}

#[derive(clap::Args, Debug)]
struct StretchArgs {
    #[command(flatten)]
    rope: RopeArgs,
    /// The length of rope under load
    #[arg(long, default_value = "10 m")]
    length: String,
    /// A load to stretch it to; a table from a tenth to the whole breaking force when not given
    #[arg(long)]
    load: Option<String>,
    /// A mass that falls onto the rope, with --fall
    #[arg(long, requires = "fall")]
    drop: Option<String>,
    /// How far the mass falls before the rope comes tight
    #[arg(long)]
    fall: Option<String>,
    /// Draw the load against extension curve to this SVG file
    #[arg(long)]
    svg: Option<std::path::PathBuf>,
}

#[derive(clap::Args, Debug)]
struct StrengthArgs {
    #[command(flatten)]
    rope: RopeArgs,
    /// The rope is wet
    #[arg(long)]
    wet: bool,
    /// The rope is tarred
    #[arg(long)]
    tarred: bool,
    /// Years since the rope was made
    #[arg(long, default_value_t = 0.0)]
    years: f64,
    /// Where it has spent those years: stored, sheltered or outdoors
    #[arg(long, default_value = "stored")]
    exposure: String,
    /// The knot or splice the load comes through
    #[arg(long)]
    end: Option<String>,
    /// What the rope is for, to give its working load; every use when not given
    #[arg(long = "use")]
    use_: Option<String>,
}

#[derive(clap::Args, Debug)]
struct HooksArgs {
    #[command(flatten)]
    rope: RopeArgs,
    /// The length the yarns are drawn out to
    #[arg(long, conflicts_with = "length")]
    walk: Option<String>,
    /// The finished rope wanted
    #[arg(long)]
    length: Option<String>,
    /// after-turn (hooks keep turning while laying) or harden-first
    #[arg(long, default_value = "after-turn")]
    method: String,
    /// Speed of the forming hooks
    #[arg(long, default_value = "60 rpm")]
    forming: String,
    /// Speed of the laying hook on the sledge
    #[arg(long, default_value = "40 rpm")]
    laying: String,
    /// Hook turns for each turn of a hand crank, to count the crank's turns
    #[arg(long)]
    ratio: Option<f64>,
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

#[derive(clap::Args, Debug)]
struct YarnArgs {
    /// The fibre
    #[arg(long)]
    fibre: String,
    /// The yarn's count, in any count unit: 3600 tex, 275 m/kg, 300 ft/lb
    #[arg(long)]
    count: String,
    /// The twist, as 40 tpm or 1 tpi
    #[arg(long, conflicts_with_all = ["angle", "factor"])]
    twist: Option<String>,
    /// The twist given as the surface angle, degrees
    #[arg(long, conflicts_with = "factor")]
    angle: Option<String>,
    /// The twist given as a tex twist factor, turns a metre times root tex
    #[arg(long)]
    factor: Option<f64>,
    /// Share of the yarn's section that is fibre
    #[arg(long)]
    packing: Option<f64>,
    /// Also print strength against twist, from none to a 45 degree surface angle
    #[arg(long)]
    curve: bool,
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

fn convert_command(quantity: &str, unit: &str, out: &mut dyn Write) -> Result<u8> {
    if unit.eq_ignore_ascii_case("all") {
        let d = Dimension::ALL
            .into_iter()
            .find(|&d| units::read(d, quantity).is_ok())
            .ok_or_else(|| units::convert(quantity, "m").unwrap_err())?;
        let base = units::read(d, quantity)?;
        let mut t = crate::table::Table::new(&["unit", "value"]);
        for (name, _) in units::units_of(d) {
            if let Some(v) = units::from_base(d, base, name) {
                if v.is_finite() {
                    t.row(vec![name.to_string(), pretty(v)]);
                }
            }
        }
        write_out(out, &format!("{quantity} is {}\n\n", d.noun()))?;
        write_out(out, &t.render())?;
        return Ok(0);
    }
    let (v, d) = units::convert(quantity, unit)?;
    write_out(out, &format!("{} {unit}    ({})\n", pretty(v), d.noun()))?;
    Ok(0)
}

fn show_command(quantity: &str, sys: System, out: &mut dyn Write) -> Result<u8> {
    let mut text = String::new();
    for d in Dimension::ALL {
        if let Ok(v) = units::read(d, quantity) {
            text.push_str(&format!("{}: {}\n", d.noun(), sys.show(d, v)));
            if d == Dimension::Length && v > 0.0 && v < 0.3 {
                text.push_str(&format!("as a rope's size: {}\n", sys.size(v)));
            }
        }
    }
    if let Ok(d) = units::size(quantity) {
        if units::length(quantity).is_err() {
            text.push_str(&format!("a rope's size: {}\n", sys.size(d)));
        }
    }
    if text.is_empty() {
        return Err(units::convert(quantity, "m").unwrap_err());
    }
    write_out(out, &text)?;
    Ok(0)
}

fn yes_no(b: bool) -> String {
    if b { "yes" } else { "no" }.to_string()
}

fn percent(fraction: f64, decimals: usize) -> String {
    format!("{}%", units::fixed(fraction * 100.0, decimals))
}

fn fibres_command(sort: &str, only: Option<&str>, out: &mut dyn Write) -> Result<u8> {
    let mut list: Vec<&Fibre> = fibre::all().collect();
    if let Some(o) = only {
        let origin = match o.trim().to_ascii_lowercase().as_str() {
            "natural" => Origin::Natural,
            "synthetic" | "man made" => Origin::Synthetic,
            _ => {
                return Err(Error::Parse {
                    what: "a fibre origin (natural or synthetic)",
                    text: o.to_string(),
                })
            }
        };
        list.retain(|f| f.origin == origin);
    }
    match sort.trim().to_ascii_lowercase().as_str() {
        "catalogue" => {}
        "name" => list.sort_by_key(|f| f.name),
        "strength" | "tenacity" => list.sort_by(|a, b| b.tenacity.total_cmp(&a.tenacity)),
        "stretch" | "elongation" => list.sort_by(|a, b| b.elongation.total_cmp(&a.elongation)),
        "density" => list.sort_by(|a, b| a.density.total_cmp(&b.density)),
        "weight" | "length" | "breaking length" => {
            list.sort_by(|a, b| b.breaking_length().total_cmp(&a.breaking_length()))
        }
        other => {
            return Err(Error::Parse {
                what: "an order (name, strength, stretch, density or weight)",
                text: other.to_string(),
            })
        }
    }
    let mut t = Table::new(&[
        "fibre", "density", "cN/tex", "wet", "stretch", "regain", "floats", "sun", "rot", "wear",
    ])
    .text_columns(&[6, 7, 8, 9]);
    for f in list {
        t.row(vec![
            f.name.to_string(),
            units::fixed(f.density, 0),
            units::fixed(f.tenacity * 100.0, 0),
            units::fixed(f.wet, 2),
            percent(f.elongation, 1),
            percent(f.regain, 1),
            yes_no(f.floats),
            f.sunlight.word().to_string(),
            f.rot.word().to_string(),
            f.wear.word().to_string(),
        ]);
    }
    write_out(out, &t.render())?;
    write_out(
        out,
        "
density in kg/m3; strength of a single fibre, dry; wet as a share of dry
",
    )?;
    Ok(0)
}

fn fibre_command(name: &str, out: &mut dyn Write) -> Result<u8> {
    let f = fibre::named(name)?;
    let origin = match f.origin {
        Origin::Natural => "natural",
        Origin::Synthetic => "synthetic",
    };
    let staple = match f.staple {
        Some(l) => format!("{} m staple", units::fixed(l, 2)),
        None => "continuous filament".to_string(),
    };
    let rows = vec![
        ("fibre", f.name.to_string()),
        ("also called", f.aliases.join(", ")),
        ("origin", format!("{origin}, {staple}")),
        ("density", format!("{} kg/m3", units::fixed(f.density, 0))),
        (
            "tenacity",
            format!(
                "{} cN/tex dry, {} wet",
                units::fixed(f.tenacity * 100.0, 0),
                units::fixed(f.tenacity * f.wet * 100.0, 0)
            ),
        ),
        (
            "stress",
            format!("{} MPa", units::fixed(f.stress() / 1e6, 0)),
        ),
        (
            "breaking length",
            format!("{} km", units::fixed(f.breaking_length(), 1)),
        ),
        ("stretch at break", percent(f.elongation, 1)),
        ("moisture regain", percent(f.regain, 1)),
        ("floats", yes_no(f.floats)),
        ("melts or chars", format!("{} C", units::fixed(f.melts, 0))),
        ("sunlight", f.sunlight.word().to_string()),
        ("rot", f.rot.word().to_string()),
        ("wear", f.wear.word().to_string()),
    ];
    write_out(out, &table::pairs(&rows))?;
    write_out(
        out,
        &format!(
            "
{}
",
            f.note
        ),
    )?;
    Ok(0)
}

fn yarn_command(a: &YarnArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let f = fibre::named(&a.fibre)?;
    let tex = units::tex(&a.count)?;
    let mut y = Yarn::new(f, tex, 0.0)?;
    if let Some(p) = a.packing {
        y = y.packed(p)?;
    }
    let twist = if let Some(t) = &a.twist {
        units::twist(t)?
    } else if let Some(deg) = &a.angle {
        let angle = units::degrees(deg)?;
        if !(0.0..std::f64::consts::FRAC_PI_2).contains(&angle) {
            return Err(Error::range(
                "a surface angle must lie between 0 and 90 degrees",
            ));
        }
        spun::twist_for_angle(angle, y.diameter())
    } else if let Some(k) = a.factor {
        spun::twist_for_factor(k, tex)
    } else {
        y.optimum_twist()
    };
    let y = y.with_twist(twist)?;
    let best = y.optimum_twist();
    let best_yarn = y.with_twist(best)?;
    let td = Dimension::Twist;
    let mut rows = vec![
        (
            "yarn",
            format!("{} {}", sys.show(Dimension::LinearDensity, tex), f.name),
        ),
        (
            "diameter",
            format!("{} mm", units::fixed(y.diameter() * 1e3, 2)),
        ),
        ("packing", units::fixed(y.packing, 2)),
        ("twist", sys.show(td, y.twist)),
        (
            "surface angle",
            format!("{} deg", units::fixed(y.surface_angle().to_degrees(), 1)),
        ),
        ("twist factor", units::fixed(y.twist_factor(), 0)),
        ("obliquity", units::fixed(y.obliquity(), 3)),
        ("fibre per yarn", units::fixed(y.retraction(), 3)),
    ];
    if f.is_staple() {
        rows.push((
            "slip below",
            format!("{} deg", units::fixed(y.critical_angle().to_degrees(), 1)),
        ));
        rows.push(("fibres gripped", percent(y.grip(), 0)));
    }
    rows.extend([
        ("efficiency", percent(y.efficiency(), 0)),
        ("tenacity", sys.show(Dimension::Tenacity, y.tenacity())),
        ("breaks at", sys.show(Dimension::Force, y.breaking_force())),
    ]);
    if f.is_staple() {
        rows.push((
            "strongest at",
            format!(
                "{}, {} deg, {}",
                sys.show(td, best),
                units::fixed(best_yarn.surface_angle().to_degrees(), 1),
                sys.show(Dimension::Force, best_yarn.breaking_force())
            ),
        ));
    } else {
        rows.push((
            "strongest at",
            "no twist: a filament cannot slip".to_string(),
        ));
    }
    write_out(out, &table::pairs(&rows))?;
    if a.curve {
        let top = spun::twist_for_angle(std::f64::consts::FRAC_PI_4, y.diameter());
        let mut t = Table::new(&["twist", "angle", "efficiency", "breaks at"]);
        for i in 0..=12 {
            let c = y.with_twist(top * i as f64 / 12.0)?;
            t.row(vec![
                sys.show(td, c.twist),
                units::fixed(c.surface_angle().to_degrees(), 1),
                percent(c.efficiency(), 1),
                sys.show(Dimension::Force, c.breaking_force()),
            ]);
        }
        write_out(
            out, "
",
        )?;
        write_out(out, &t.render())?;
    }
    Ok(0)
}

fn measure_command(
    size: &str,
    lay: Option<&str>,
    count: Option<(f64, &str)>,
    strands: usize,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    let d = units::size(size)?;
    let lay = match (lay, count) {
        (Some(l), _) => units::read_positive(Dimension::Length, l)?,
        (None, Some((n, over))) => {
            crate::measure::lay_from_count(n, units::read_positive(Dimension::Length, over)?)?
        }
        (None, None) => {
            return Err(Error::spec(
                "give the --lay, or --lays counted --over a length",
            ))
        }
    };
    let m = crate::measure::measure(strands, d, lay)?;
    let h = m.hardness();
    let rows = vec![
        ("rope", format!("{}, {strands} strands", sys.size(d))),
        (
            "lay length",
            format!(
                "{} mm, {} diameters",
                units::fixed(lay * 1e3, 1),
                units::fixed(m.ratio(), 2)
            ),
        ),
        (
            "lay angle",
            format!("{} deg", units::fixed(m.angle.to_degrees(), 1)),
        ),
        (
            "strands",
            format!("{} mm across", units::fixed(m.strand * 1e3, 1)),
        ),
        ("strand per rope", units::fixed(m.take_up(), 3)),
        ("turns a fathom", units::fixed(m.turns_in(units::FATHOM), 1)),
        (
            "laid",
            format!(
                "{} ({} is {} deg)",
                h.name(),
                h.name(),
                units::fixed(h.lay_degrees(), 0)
            ),
        ),
    ];
    write_out(out, &table::pairs(&rows))?;
    Ok(0)
}

fn degrees_text(radians: f64) -> String {
    format!("{} deg", units::fixed(radians.to_degrees(), 1))
}

fn design_command(a: &RopeArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let d = a.design()?;
    let r = &d.rope;
    let g = &d.geometry;
    let y = r.yarn();
    let strands = r.construction.kind.strands();
    let plate = crate::packing::plate(r.yarns)?;
    let plate_text: Vec<String> = plate.iter().map(|n| n.to_string()).collect();
    let td = Dimension::Twist;
    let mut rows = vec![
        (
            "rope",
            format!(
                "{} {} {}",
                sys.size(g.diameter),
                r.fibre.name,
                r.construction.describe()
            ),
        ),
        (
            "ordered",
            format!(
                "{}, comes out {}{}%",
                sys.size(d.wanted),
                if d.error() >= 0.0 { "+" } else { "" },
                units::fixed(d.error() * 100.0, 1)
            ),
        ),
        ("hardness", a.hardness.trim().to_ascii_lowercase()),
        (
            "yarn",
            format!(
                "{}, {} {}, surface {}",
                sys.show(Dimension::LinearDensity, r.yarn_tex),
                sys.show(td, y.twist),
                y.hand.letter(),
                degrees_text(r.angles.yarn)
            ),
        ),
        (
            "yarns a strand",
            format!("{} (plate rings {})", r.yarns, plate_text.join(" + ")),
        ),
        (
            "strand",
            format!(
                "{} mm, {} {}, yarns at {}",
                units::fixed(g.strand_diameter * 1e3, 1),
                sys.show(td, g.strand_twist),
                r.construction.hands()[1].letter(),
                degrees_text(r.angles.strand)
            ),
        ),
        (
            "lay",
            format!(
                "{} strands at {}, {} mm a turn ({} diameters)",
                strands,
                degrees_text(r.angles.lay),
                units::fixed(g.lay_length * 1e3, 0),
                units::fixed(g.lay_length / g.rope_diameter, 2)
            ),
        ),
    ];
    if let Some(h) = g.heart {
        rows.push(("heart", format!("{} mm", units::fixed(h * 1e3, 1))));
    }
    if let Some(c) = g.cable {
        rows.push((
            "hawsers",
            format!(
                "3 of {} at {}, {} mm a turn",
                sys.size(g.rope_diameter),
                degrees_text(r.angles.cable),
                units::fixed(c.lay * 1e3, 0)
            ),
        ));
    }
    let coil = 120.0 * units::FATHOM;
    rows.extend([
        (
            "weight",
            format!(
                "{} a 100 m, {} a 120 fathom coil",
                sys.show(Dimension::Mass, g.mass * 100.0),
                sys.show(Dimension::Mass, g.mass * coil)
            ),
        ),
        (
            "yarn a metre",
            format!(
                "{} m of yarn in each metre of rope",
                units::fixed(g.yarn_per_metre(strands, r.yarns), 1)
            ),
        ),
    ]);
    let torque = crate::form::torque_factor(r)?;
    rows.push((
        "under load",
        format!(
            "{} (torque {} of tension times diameter)",
            crate::form::behaviour(torque),
            units::fixed(torque, 3)
        ),
    ));
    rows.push((
        "looks",
        crate::form::looks(crate::form::surface_yarn_degrees(r)).to_string(),
    ));
    write_out(out, &table::pairs(&rows))?;
    Ok(0)
}

fn walk_command(
    a: &RopeArgs,
    walk: Option<&str>,
    length: Option<&str>,
    waste: &str,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    let d = a.design()?;
    let g = &d.geometry;
    let waste = units::read(Dimension::Length, waste)?;
    let length = match (walk, length) {
        (Some(w), _) => {
            let w =
                crate::walk::Walk::with_waste(units::read_positive(Dimension::Length, w)?, waste)?;
            crate::walk::rope_from_walk(&w, g)
        }
        (None, Some(l)) => units::read_positive(Dimension::Length, l)?,
        (None, None) => {
            return Err(Error::spec(
                "give the --walk, or the --length of rope wanted",
            ))
        }
    };
    let b = crate::walk::bill(&d.rope, length, waste)?;
    let l = Dimension::Length;
    let m = Dimension::Mass;
    let rows = vec![
        (
            "rope",
            format!(
                "{} {} {}",
                sys.size(g.diameter),
                d.rope.fibre.name,
                d.rope.construction.kind.name()
            ),
        ),
        (
            "walk",
            format!("{} ({} m)", sys.show(l, b.walk), units::fixed(b.walk, 1)),
        ),
        (
            "rope made",
            format!("{} ({} m)", sys.show(l, b.rope), units::fixed(b.rope, 1)),
        ),
        (
            "contraction",
            format!(
                "{} of yarn for each of rope, {} of the walk comes out as rope",
                units::fixed(crate::walk::contraction(g), 3),
                percent(b.rope / b.walk, 0)
            ),
        ),
        ("yarns drawn out", b.yarns.to_string()),
        (
            "yarn",
            format!(
                "{} m, {}",
                units::fixed(b.yarn_length, 0),
                sys.show(m, b.yarn_mass)
            ),
        ),
        (
            "fibre to buy",
            format!(
                "{}, spinning waste {}",
                sys.show(m, b.fibre_mass),
                percent(crate::walk::spinning_waste(&d.rope), 0)
            ),
        ),
        (
            "rope weighs",
            format!(
                "{}, {} of the yarn",
                sys.show(m, b.rope_mass),
                percent(b.yield_share(), 1)
            ),
        ),
    ];
    write_out(out, &table::pairs(&rows))?;
    Ok(0)
}

fn hooks_command(a: &HooksArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    use crate::hooks::{self, Method};
    let d = a.rope.design()?;
    let g = &d.geometry;
    let method = Method::parse(&a.method)?;
    let drawn = match (&a.walk, &a.length) {
        (Some(w), _) => units::read_positive(Dimension::Length, w)?,
        (None, Some(l)) => {
            let rope = units::read_positive(Dimension::Length, l)?;
            crate::walk::walk_for_rope(rope, 0.0, g)?
        }
        (None, None) => {
            return Err(Error::spec(
                "give the --walk, or the --length of rope wanted",
            ))
        }
    };
    let t = hooks::turns(g, drawn, method)?;
    let forming_rpm = units::read_positive(Dimension::Rotation, &a.forming)?;
    let laying_rpm = units::read_positive(Dimension::Rotation, &a.laying)?;
    let l = Dimension::Length;
    let stage = if g.cable.is_some() {
        "each hawser"
    } else {
        "the rope"
    };
    let mut rows = vec![
        ("drawn out", sys.show(l, t.drawn)),
        (
            "strands formed",
            format!(
                "{}, the sledge comes up {}",
                sys.show(l, t.strand),
                sys.show(l, t.forming_travel())
            ),
        ),
        (
            "laid",
            format!(
                "{} {stage}, the sledge comes up {}",
                sys.show(l, t.rope),
                sys.show(l, t.laying_travel())
            ),
        ),
        (
            "forming hooks",
            format!("{} turns each before laying", units::fixed(t.forming, 0)),
        ),
        (
            "laying hook",
            format!("{} turns", units::fixed(t.laying, 0)),
        ),
    ];
    match method {
        Method::AfterTurn => rows.push((
            "after-turn",
            format!("{} turns each while laying", units::fixed(t.after, 0)),
        )),
        Method::HardenFirst => rows.push((
            "hardening",
            format!(
                "{} of the forming turns put back what laying takes out",
                units::fixed(t.laying, 0)
            ),
        )),
    }
    if let Some(ratio) = a.ratio {
        rows.push((
            "crank",
            format!(
                "{} turns forming, {} laying",
                units::fixed(hooks::crank_turns(t.forming_total(), ratio)?, 0),
                units::fixed(hooks::crank_turns(t.laying, ratio)?, 0)
            ),
        ));
    }
    let mut minutes = t.minutes(forming_rpm, laying_rpm)?;
    if g.cable.is_some() {
        let (turns, cable) = hooks::cable_turns(g, t.rope)?;
        rows.push((
            "cable",
            format!(
                "{} turns of the laying hook make {}",
                units::fixed(turns, 0),
                sys.show(l, cable)
            ),
        ));
        minutes = 3.0 * minutes + turns / laying_rpm;
    }
    rows.push((
        "time",
        format!(
            "{} at the hooks",
            units::fixed(minutes, 0).to_string() + " min"
        ),
    ));
    write_out(out, &table::pairs(&rows))?;
    Ok(0)
}

fn strength_command(a: &StrengthArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    use crate::strength::{self, Condition, Exposure};
    let d = a.rope.design()?;
    let r = &d.rope;
    let g = &d.geometry;
    let s = strength::breaking_force(r)?;
    let f = Dimension::Force;
    let mut t = Table::new(&["step", "share", "force"]);
    let all = s.yarn * s.yarns as f64;
    t.row(vec![
        format!("{} yarns pulled straight", s.yarns),
        String::new(),
        sys.show(f, all),
    ]);
    let mut running = all;
    for (name, share) in [
        ("yarns lie at an angle in the strand", s.strand),
        ("strands lie at an angle in the rope", s.lay),
        ("hawsers lie at an angle in the cable", s.cable),
        ("yarns share the load unevenly", s.realisation),
    ] {
        if share < 1.0 {
            running *= share;
            t.row(vec![
                name.to_string(),
                percent(share, 1),
                sys.show(f, running),
            ]);
        }
    }
    write_out(
        out,
        &format!(
            "{} {} {}

",
            sys.size(g.diameter),
            r.fibre.name,
            r.construction.kind.name()
        ),
    )?;
    write_out(out, &t.render())?;
    let guide = strength::guide(r.fibre, r.construction.kind, g.diameter)?;
    let mut rows = vec![
        (
            "built up",
            format!(
                "{}, {} of the yarns",
                sys.show(f, s.force),
                percent(s.efficiency(), 0)
            ),
        ),
        (
            "tables give",
            format!(
                "{} for a {} {} of this size",
                sys.show(f, guide),
                r.fibre.name,
                r.construction.kind.name()
            ),
        ),
    ];
    let girth = g.girth() / units::INCH;
    if let Ok(old) = strength::old_rule(r.fibre, girth) {
        rows.push(("old girth rule", sys.show(f, old)));
    }
    let breaking = s.force.min(guide);
    rows.push(("taken as", format!("{}, the lower", sys.show(f, breaking))));
    let c = Condition {
        wet: a.wet,
        tarred: a.tarred,
        years: a.years,
        exposure: Exposure::parse(&a.exposure)?,
    };
    let (kept, steps) = strength::condition_factor(r.fibre, &c)?;
    let mut now = breaking * kept;
    let mut extra = Vec::new();
    for (name, share) in &steps {
        extra.push((name.clone(), percent(*share, 0)));
    }
    let end = a.end.as_deref().map(crate::knots::named).transpose()?;
    if let Some(e) = end {
        now *= e.efficiency;
        extra.push((
            format!("through {}", with_article(e.name)),
            percent(e.efficiency, 0),
        ));
    }
    write_out(
        out, "
",
    )?;
    write_out(out, &table::pairs(&rows))?;
    if !extra.is_empty() {
        let mut ct = Table::new(&["condition", "keeps"]);
        for (n, v) in extra {
            ct.row(vec![n, v]);
        }
        write_out(
            out, "
",
        )?;
        write_out(out, &ct.render())?;
        write_out(
            out,
            &format!(
                "breaks at {}
",
                sys.show(f, now)
            ),
        )?;
    }
    let uses: Vec<&crate::knots::Use> = match &a.use_ {
        Some(u) => vec![crate::knots::use_named(u)?],
        None => crate::knots::uses().iter().collect(),
    };
    let mut wt = Table::new(&["use", "factor", "working load"]);
    for u in uses {
        wt.row(vec![
            u.name.to_string(),
            units::fixed(u.factor, 0),
            sys.show(f, now / u.factor),
        ]);
    }
    write_out(
        out, "
",
    )?;
    write_out(out, &wt.render())?;
    Ok(0)
}

fn stretch_command(a: &StretchArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    use crate::elastic::{self, Curve};
    let d = a.rope.design()?;
    let r = &d.rope;
    let g = &d.geometry;
    let built = crate::strength::breaking_force(r)?.force;
    let breaking = built.min(crate::strength::guide(
        r.fibre,
        r.construction.kind,
        g.diameter,
    )?);
    let c = Curve::of(r.fibre, g, breaking)?;
    let length = units::read_positive(Dimension::Length, &a.length)?;
    let (f, l) = (Dimension::Force, Dimension::Length);
    let rows = vec![
        (
            "rope",
            format!(
                "{} {} {}, {} long",
                sys.size(g.diameter),
                r.fibre.name,
                r.construction.kind.name(),
                sys.show(l, length)
            ),
        ),
        (
            "breaks at",
            format!(
                "{}, stretched {}",
                sys.show(f, breaking),
                percent(c.strain, 1)
            ),
        ),
        (
            "energy to break",
            format!(
                "{} a metre",
                sys.show(Dimension::Energy, c.energy_to_break())
            ),
        ),
        (
            "first stretch kept",
            percent(1.0 - elastic::recovery(r.fibre), 0),
        ),
    ];
    write_out(out, &table::pairs(&rows))?;
    if let Some(load) = &a.load {
        let load = units::read(Dimension::Force, load)?;
        if load > breaking {
            return Err(Error::range(format!(
                "{} is more than the rope's breaking force of {}",
                sys.show(f, load),
                sys.show(f, breaking)
            )));
        }
        let rows = vec![
            (
                "under",
                format!(
                    "{}, {} of breaking",
                    sys.show(f, load),
                    percent(load / breaking, 0)
                ),
            ),
            (
                "stretches",
                format!(
                    "{} ({})",
                    sys.show(l, elastic::stretch(&c, length, load)?),
                    percent(c.strain_at(load), 1)
                ),
            ),
            (
                "stays stretched",
                sys.show(l, elastic::set(&c, r.fibre, length, load)?),
            ),
            (
                "stores",
                sys.show(Dimension::Energy, c.energy_to(load) * length),
            ),
        ];
        write_out(
            out, "
",
        )?;
        write_out(out, &table::pairs(&rows))?;
    } else {
        let mut t = Table::new(&["load", "share", "strain", "stretch", "stiffness"]);
        for i in 1..=10 {
            let load = breaking * i as f64 / 10.0;
            t.row(vec![
                sys.show(f, load),
                percent(i as f64 / 10.0, 0),
                percent(c.strain_at(load), 1),
                sys.show(l, c.strain_at(load) * length),
                format!("{}/%", sys.show(f, c.stiffness_at(load) / 100.0)),
            ]);
        }
        write_out(
            out, "
",
        )?;
        write_out(out, &t.render())?;
    }
    if let Some(path) = &a.svg {
        let (unit, _) = sys.unit(f);
        let mut chart = crate::svg::Chart::new(
            &format!(
                "{} {} {}",
                sys.size(g.diameter),
                r.fibre.name,
                r.construction.kind.name()
            ),
            "strain, per cent",
            unit,
        );
        let pts: Vec<(f64, f64)> = (0..=40)
            .map(|i| {
                let load = breaking * i as f64 / 40.0;
                (c.strain_at(load) * 100.0, sys.value(f, load))
            })
            .collect();
        chart.add("new rope", pts);
        crate::svg::save(path, &chart.render())?;
        write_out(
            out,
            &format!(
                "
drawn to {}
",
                path.display()
            ),
        )?;
    }
    if let (Some(m), Some(h)) = (&a.drop, &a.fall) {
        let mass = units::read_positive(Dimension::Mass, m)?;
        let fall = units::read(Dimension::Length, h)?;
        let text = match elastic::arrest(&c, length, mass, fall)? {
            Some(peak) => format!(
                "{} falling {} is caught at {}, {} of the breaking force",
                sys.show(Dimension::Mass, mass),
                sys.show(l, fall),
                sys.show(f, peak),
                percent(peak / breaking, 0)
            ),
            None => format!(
                "{} falling {} breaks the rope: it cannot store the energy",
                sys.show(Dimension::Mass, mass),
                sys.show(l, fall)
            ),
        };
        write_out(
            out,
            &format!(
                "
{text}
"
            ),
        )?;
    }
    Ok(0)
}

fn splice_command(a: &SpliceArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    use crate::splice::{self, Kind as SpliceKind};
    let d = a.rope.design()?;
    let g = &d.geometry;
    let f = d.rope.fibre;
    let l = Dimension::Length;
    let eye = match (&a.eye, &a.thimble) {
        (Some(e), _) => Some(units::read_positive(l, e)?),
        (None, Some(t)) => Some(splice::eye_for_pin(
            units::read_positive(l, t)?,
            g.diameter,
        )?),
        (None, None) => None,
    };
    let kinds: Vec<SpliceKind> = a
        .ends
        .split(',')
        .map(SpliceKind::parse)
        .collect::<Result<_>>()?;
    if kinds.is_empty() || kinds.len() > 2 {
        return Err(Error::spec("a rope has one or two ends to splice"));
    }
    let lay = g.cable.map_or(g.lay_length, |c| c.lay);
    let mut made = Vec::new();
    for k in &kinds {
        let wanted = if *k == SpliceKind::Eye {
            Some(eye.ok_or_else(|| Error::spec("an eye splice needs --eye or --thimble"))?)
        } else {
            None
        };
        made.push(splice::splice(*k, f, g.diameter, lay, wanted)?);
    }
    write_out(
        out,
        &format!(
            "{} {} {}, {} full tucks

",
            sys.size(g.diameter),
            f.name,
            d.rope.construction.kind.name(),
            splice::tucks(f)
        ),
    )?;
    let mut t = Table::new(&["splice", "unlay", "along the rope", "uses", "keeps"]);
    for s in &made {
        let keeps =
            crate::knots::named(s.kind.name()).map_or("".to_string(), |k| percent(k.efficiency, 0));
        let name = match s.eye {
            Some(e) => format!("{} of {}", s.kind.name(), sys.show(l, e)),
            None => s.kind.name().to_string(),
        };
        t.row(vec![
            name,
            sys.show(l, s.unlay),
            sys.show(l, s.length),
            sys.show(l, s.consumed),
            keeps,
        ]);
    }
    write_out(out, &t.render())?;
    if let Some(fin) = &a.finished {
        let finished = units::read_positive(l, fin)?;
        let refs: Vec<&splice::Splice> = made.iter().collect();
        let cut = splice::cut_length(finished, &refs)?;
        write_out(
            out,
            &format!(
                "
cut {} for {} finished, {} with the splices
",
                sys.show(l, cut),
                sys.show(l, finished),
                sys.show(Dimension::Mass, cut * g.mass)
            ),
        )?;
    }
    Ok(0)
}

fn coil_command(
    a: &RopeArgs,
    length: &str,
    former: &str,
    height: &str,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    let d = a.design()?;
    let g = &d.geometry;
    let l = Dimension::Length;
    let length = units::read_positive(l, length)?;
    let c = crate::winding::coil(
        length,
        g.diameter,
        units::read_positive(l, former)?,
        units::read_positive(l, height)?,
    )?;
    let rows = vec![
        (
            "rope",
            format!(
                "{} {} {}",
                sys.size(g.diameter),
                d.rope.fibre.name,
                d.rope.construction.kind.name()
            ),
        ),
        (
            "coil",
            format!(
                "{} long, {} high round a {} former",
                sys.show(l, c.length),
                sys.show(l, c.height),
                sys.show(l, c.inside)
            ),
        ),
        (
            "outside",
            format!("{} mm across", units::fixed(c.outside * 1e3, 0)),
        ),
        ("weighs", sys.show(Dimension::Mass, g.mass * length)),
    ];
    write_out(out, &table::pairs(&rows))?;
    Ok(0)
}

#[allow(clippy::too_many_arguments)]
fn reel_command(
    a: &RopeArgs,
    flange: &str,
    barrel: &str,
    width: &str,
    length: Option<&str>,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    let d = a.design()?;
    let g = &d.geometry;
    let l = Dimension::Length;
    let reel = crate::winding::Reel::new(
        units::read_positive(l, flange)?,
        units::read_positive(l, barrel)?,
        units::read_positive(l, width)?,
    )?;
    let layers = reel.layers(g.diameter)?;
    if layers.is_empty() {
        return Err(Error::range(
            "not one layer of this rope fits below the flange rim",
        ));
    }
    let mut t = Table::new(&["layer", "diameter", "turns", "length", "total"]);
    let mut total = 0.0;
    for (i, layer) in layers.iter().enumerate() {
        total += layer.length;
        t.row(vec![
            (i + 1).to_string(),
            format!("{} mm", units::fixed(layer.pitch * 1e3, 0)),
            layer.turns.to_string(),
            sys.show(l, layer.length),
            sys.show(l, total),
        ]);
    }
    write_out(
        out,
        &format!(
            "{} {} on a reel {} mm across

",
            sys.size(g.diameter),
            d.rope.fibre.name,
            units::fixed(reel.flange * 1e3, 0)
        ),
    )?;
    write_out(out, &t.render())?;
    write_out(
        out,
        &format!(
            "
holds {}, {} of rope
",
            sys.show(l, total),
            sys.show(Dimension::Mass, total * g.mass)
        ),
    )?;
    if let Some(len) = length {
        let len = units::read_positive(l, len)?;
        let (n, outside) = reel.wind(g.diameter, len)?;
        write_out(
            out,
            &format!(
                "{} takes {n} layers, {} mm across the rope
",
                sys.show(l, len),
                units::fixed(outside * 1e3, 0)
            ),
        )?;
    }
    Ok(0)
}

#[allow(clippy::too_many_arguments)]
fn tar_command(
    a: &RopeArgs,
    length: &str,
    level: &str,
    draw: &str,
    ends: usize,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    use crate::tar::{self, Level};
    let d = a.design()?;
    tar::check_fibre(d.rope.fibre)?;
    let level = Level::parse(level)?;
    let length = units::read_positive(Dimension::Length, length)?;
    let b = crate::walk::bill(&d.rope, length, units::FATHOM)?;
    let taken = tar::tar_for(b.yarn_mass, level)?;
    let speed = units::read_positive(Dimension::Speed, draw)? * 60.0;
    let minutes = tar::kettle_minutes(b.yarn_length, speed, ends)?;
    let m = Dimension::Mass;
    let g = &d.geometry;
    let rows = vec![
        (
            "rope",
            format!(
                "{} of {} {} {}",
                sys.show(Dimension::Length, length),
                sys.size(g.diameter),
                d.rope.fibre.name,
                d.rope.construction.kind.name()
            ),
        ),
        (
            "yarn",
            format!(
                "{} m, {}",
                units::fixed(b.yarn_length, 0),
                sys.show(m, b.yarn_mass)
            ),
        ),
        (
            "tarring",
            format!(
                "{}, {} of the yarn's weight",
                level.name(),
                percent(level.take_up(), 0)
            ),
        ),
        ("tar taken up", sys.show(m, taken)),
        ("kettle charge", sys.show(m, tar::kettle_charge(taken))),
        (
            "in the kettle",
            format!(
                "{} h at {} with {ends} ends",
                units::fixed(minutes / 60.0, 1),
                sys.show(Dimension::Speed, speed / 60.0)
            ),
        ),
        (
            "tarred rope",
            format!(
                "{} a 100 m",
                sys.show(m, tar::tarred_mass(g.mass, level) * 100.0)
            ),
        ),
        ("strength kept", percent(level.strength_kept(), 0)),
    ];
    write_out(out, &table::pairs(&rows))?;
    Ok(0)
}

fn braid_command(
    fibre_name: &str,
    size: &str,
    strands: usize,
    angle: &str,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    use crate::braid::{self, Braid};
    let f = fibre::named(fibre_name)?;
    let d = units::size(size)?;
    let b = Braid::new(f, strands, d, units::degrees(angle)?)?;
    let yarn_tenacity = f.tenacity * crate::yarn::bundle_efficiency(f);
    let breaking = b.breaking_force(yarn_tenacity) * crate::strength::realisation(d);
    let laid = crate::design::design(&Spec::new(Kind::Hawser, f, d)?)?;
    let laid_strength = crate::strength::breaking_force(&laid.rope)?.force;
    let fd = Dimension::Force;
    let rows = vec![
        (
            "braid",
            format!("{} {} {}", sys.size(d), f.name, braid::pattern(strands)?),
        ),
        (
            "angle",
            format!(
                "{}, a turn in {} mm",
                degrees_text(b.angle),
                units::fixed(b.lay() * 1e3, 0)
            ),
        ),
        (
            "picks",
            format!("{} a metre", units::fixed(b.picks_per_metre(), 1)),
        ),
        (
            "strands",
            format!(
                "{} each",
                sys.show(Dimension::LinearDensity, b.strand_tex())
            ),
        ),
        (
            "weight",
            format!("{} a 100 m", sys.show(Dimension::Mass, b.mass() * 100.0)),
        ),
        (
            "breaks at",
            format!(
                "{}, {} of its strands",
                sys.show(fd, breaking),
                percent(b.efficiency(), 0)
            ),
        ),
        (
            "laid hawser",
            format!(
                "{} and {} a 100 m",
                sys.show(fd, laid_strength),
                sys.show(Dimension::Mass, laid.geometry.mass * 100.0)
            ),
        ),
        (
            "under load",
            "no torque: half the strands turn each way".to_string(),
        ),
    ];
    write_out(out, &table::pairs(&rows))?;
    Ok(0)
}

fn compare_command(
    size: Option<&str>,
    load: Option<&str>,
    use_: &str,
    kind: &str,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    use crate::select::{self, Job};
    let kind = Kind::parse(kind)?;
    let use_ = crate::knots::use_named(use_)?;
    let f = Dimension::Force;
    let m = Dimension::Mass;
    match (size, load) {
        (Some(size), _) => {
            let d = units::size(size)?;
            let mut t = Table::new(&[
                "fibre",
                "breaks at",
                "working load",
                "a 100 m",
                "stretch",
                "floats",
            ]);
            for fib in fibre::all() {
                let job = Job {
                    fibre: fib,
                    kind,
                    hardness: Hardness::Medium,
                    load: 1.0,
                    end: None,
                    use_,
                };
                let c = select::candidate(&job, d)?;
                let des = crate::design::design(&Spec::new(kind, fib, d)?)?;
                let strain = crate::elastic::strain_at_break(fib, &des.geometry);
                t.row(vec![
                    fib.name.to_string(),
                    sys.show(f, c.breaking),
                    sys.show(f, c.working),
                    sys.show(m, c.mass * 100.0),
                    percent(strain, 0),
                    yes_no(fib.floats),
                ]);
            }
            write_out(
                out,
                &format!(
                    "{} {} ropes, working loads for {} (factor {})

",
                    sys.size(d),
                    kind.name(),
                    use_.name,
                    units::fixed(use_.factor, 0)
                ),
            )?;
            write_out(out, &t.render())?;
        }
        (None, Some(load)) => {
            let load = units::read_positive(f, load)?;
            let mut t = Table::new(&["fibre", "size", "breaks at", "a 100 m"]);
            for fib in fibre::all() {
                let job = Job {
                    fibre: fib,
                    kind,
                    hardness: Hardness::Medium,
                    load,
                    end: None,
                    use_,
                };
                match select::choose(&job, sys) {
                    Ok((c, _)) => t.row(vec![
                        fib.name.to_string(),
                        sys.size(c.diameter),
                        sys.show(f, c.breaking),
                        sys.show(m, c.mass * 100.0),
                    ]),
                    Err(_) => t.row(vec![
                        fib.name.to_string(),
                        "none in stock".to_string(),
                        String::new(),
                        String::new(),
                    ]),
                }
            }
            write_out(
                out,
                &format!(
                    "{} {} for {} (factor {})

",
                    sys.show(f, load),
                    kind.name(),
                    use_.name,
                    units::fixed(use_.factor, 0)
                ),
            )?;
            write_out(out, &t.render())?;
        }
        (None, None) => return Err(Error::spec("give a --size to compare at, or a --load")),
    }
    Ok(0)
}

fn draw_command(
    a: &RopeArgs,
    view: &str,
    lays: f64,
    path: &std::path::Path,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    let d = a.design()?;
    let r = &d.rope;
    let title = format!(
        "{} {} {}",
        sys.size(d.geometry.diameter),
        r.fibre.name,
        r.construction.kind.name()
    );
    let svg = match view.trim().to_ascii_lowercase().as_str() {
        "section" => crate::drawings::section(r, &format!("{title}, cut square"))?,
        "plate" => {
            crate::drawings::plate(r, &format!("register plate, {} yarns a strand", r.yarns))?
        }
        "side" => {
            crate::drawings::side(r, lays, &format!("{title}, {}", r.construction.describe()))?
        }
        other => {
            return Err(Error::Parse {
                what: "a view (section, side or plate)",
                text: other.to_string(),
            })
        }
    };
    crate::svg::save(path, &svg)?;
    write_out(
        out,
        &format!("{title}: {view} drawn to {}\n", path.display()),
    )?;
    Ok(0)
}

/// A name with "a" or "an" before it, as English wants.
pub fn with_article(name: &str) -> String {
    let an = name.starts_with(['a', 'e', 'i', 'o', 'u']);
    format!("{} {name}", if an { "an" } else { "a" })
}

fn knots_command(out: &mut dyn Write) -> Result<u8> {
    let mut t = Table::new(&["knot or splice", "keeps", "note"]).text_columns(&[2]);
    for k in crate::knots::all() {
        t.row(vec![
            k.name.to_string(),
            percent(k.efficiency, 0),
            k.note.to_string(),
        ]);
    }
    write_out(out, &t.render())?;
    let mut u = Table::new(&["use", "factor", "note"]).text_columns(&[2]);
    for x in crate::knots::uses() {
        u.row(vec![
            x.name.to_string(),
            units::fixed(x.factor, 0),
            x.note.to_string(),
        ]);
    }
    write_out(
        out, "
",
    )?;
    write_out(out, &u.render())?;
    Ok(0)
}

#[allow(clippy::too_many_arguments)]
fn size_command(
    fibre_name: &str,
    load: &str,
    use_: &str,
    end: Option<&str>,
    kind: &str,
    hardness: &str,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    use crate::select::{self, Job};
    let end = end.map(crate::knots::named).transpose()?;
    let job = Job {
        fibre: fibre::named(fibre_name)?,
        kind: Kind::parse(kind)?,
        hardness: Hardness::parse(hardness)?,
        load: units::read_positive(Dimension::Force, load)?,
        end,
        use_: crate::knots::use_named(use_)?,
    };
    let (pick, around) = select::choose(&job, sys)?;
    let f = Dimension::Force;
    let through = end.map_or(String::new(), |e| {
        format!(" through {}", with_article(e.name))
    });
    write_out(
        out,
        &format!(
            "{} {} {} carries {} for {} (factor {}){through}

",
            sys.size(pick.diameter),
            job.fibre.name,
            job.kind.name(),
            sys.show(f, job.load),
            job.use_.name,
            units::fixed(job.use_.factor, 0)
        ),
    )?;
    let mut t = Table::new(&["size", "breaks at", "working load", "weight", ""]).text_columns(&[4]);
    for c in around {
        let mark = if c.diameter == pick.diameter {
            "chosen"
        } else if c.working < job.load {
            "too weak"
        } else {
            ""
        };
        t.row(vec![
            sys.size(c.diameter),
            sys.show(f, c.breaking),
            sys.show(f, c.working),
            format!("{} a 100 m", sys.show(Dimension::Mass, c.mass * 100.0)),
            mark.to_string(),
        ]);
    }
    write_out(out, &t.render())?;
    Ok(0)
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
        Command::Design(a) => design_command(&a, sys, out),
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
        } => coil_command(&rope, &length, &former, &height, sys, out),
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
