//! The command line: parse the arguments, run one command, write to the given output.
//!
//! Exit codes: 0 for an answer, 2 for an error, 3 when a check found something to look at.

use std::io::Write;

use clap::{Parser, Subcommand};

use crate::error::{Error, Result};
use crate::fibre::{self, Fibre, Origin};
use crate::table::{self, Table};
use crate::units::{self, Dimension, System};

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
    }
}
