//! The command line: parse the arguments, run one command, write to the given output.
//!
//! Exit codes: 0 for an answer, 2 for an error, 3 when a check found something to look at.

use std::io::Write;

use clap::{Parser, Subcommand};

use crate::error::{Error, Result};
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
    }
}
