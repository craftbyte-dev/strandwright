//! Commands for quantities: converting and showing them.

use super::*;

pub(super) fn convert_command(quantity: &str, unit: &str, out: &mut dyn Write) -> Result<u8> {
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

pub(super) fn show_command(quantity: &str, sys: System, out: &mut dyn Write) -> Result<u8> {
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

pub(super) fn explain_command(topic: Option<&str>, out: &mut dyn Write) -> Result<u8> {
    match topic {
        None => {
            let mut t = Table::new(&["topic", "about"]).text_columns(&[1]);
            for x in crate::topics::all() {
                t.row(vec![x.name.to_string(), x.summary.to_string()]);
            }
            write_out(out, &t.render())?;
            write_out(out, "\nexplain a topic with: strandwright explain lay\n")?;
        }
        Some(name) => {
            let x = crate::topics::find(name)?;
            write_out(out, &format!("{}: {}\n\n", x.name, x.summary))?;
            write_out(out, &crate::topics::wrap(x.text, 88))?;
        }
    }
    Ok(0)
}

pub(super) fn new_command(
    name: &str,
    walk: &str,
    fibre: &str,
    currency: &str,
    output: Option<&std::path::Path>,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    let s = crate::template::Starter {
        name: name.to_string(),
        walk: units::read_positive(Dimension::Length, walk)?,
        system: sys,
        fibre: fibre.to_string(),
        currency: currency.to_string(),
    };
    let text = crate::template::order_book(&s)?;
    match output {
        Some(p) => {
            std::fs::write(p, &text).map_err(|e| Error::io(p, e))?;
            write_out(
                out,
                &format!("an order book for {name} written to {}\n", p.display()),
            )?;
        }
        None => write_out(out, &text)?,
    }
    Ok(0)
}

/// The catalogues `list` knows, with what each holds.
pub(super) const LISTS: [(&str, &str); 8] = [
    ("constructions", "hawser, shroud and cable lay"),
    ("hardness", "soft, medium and hard lay and their angles"),
    (
        "uses",
        "what a rope is for, and the factor its working load is kept under",
    ),
    (
        "splices",
        "eye, short, long and back splices and the tucks they want",
    ),
    ("tar", "tarring, the tar taken up and the strength kept"),
    ("sizes", "the stock sizes rope is sold in"),
    ("units", "every unit the readers know, by kind"),
    ("rules", "the rules the check applies to an order book"),
];

pub(super) fn list_command(what: Option<&str>, sys: System, out: &mut dyn Write) -> Result<u8> {
    let Some(what) = what else {
        let mut t = Table::new(&["list", "holds"]).text_columns(&[1]);
        for (name, holds) in LISTS {
            t.row(vec![name.to_string(), holds.to_string()]);
        }
        write_out(out, &t.render())?;
        write_out(
            out,
            "\nthe fibres and the knots have commands of their own: fibres, knots\n",
        )?;
        return Ok(0);
    };
    let text = match what.trim().to_ascii_lowercase().as_str() {
        "constructions" => {
            let mut t =
                Table::new(&["construction", "strands", "lay", "note"]).text_columns(&[2, 3]);
            for k in Kind::ALL {
                let c = Construction::usual(k);
                let hand = match c.lay {
                    spun::Hand::Z => "right",
                    spun::Hand::S => "left",
                };
                t.row(vec![
                    k.name().to_string(),
                    k.strands().to_string(),
                    hand.to_string(),
                    k.note().to_string(),
                ]);
            }
            t.render()
        }
        "hardness" => {
            let mut t = Table::new(&["hardness", "lay", "strand", "note"]).text_columns(&[3]);
            for h in Hardness::ALL {
                t.row(vec![
                    h.name().to_string(),
                    format!("{} deg", units::fixed(h.lay_degrees(), 0)),
                    format!("{} deg", units::fixed(h.strand_degrees(), 0)),
                    h.note().to_string(),
                ]);
            }
            t.render()
        }
        "uses" => {
            let mut t = Table::new(&["use", "factor", "note"]).text_columns(&[2]);
            for u in crate::knots::uses() {
                t.row(vec![
                    u.name.to_string(),
                    units::fixed(u.factor, 0),
                    u.note.to_string(),
                ]);
            }
            t.render()
        }
        "splices" => {
            use crate::splice::Kind as S;
            let mut t = Table::new(&["splice", "keeps", "natural", "synthetic", "high modulus"]);
            let tucks = |name: &str| {
                crate::splice::tucks(fibre::named(name).expect("in the catalogue")).to_string()
            };
            for k in [S::Eye, S::Short, S::Long, S::Back] {
                let keeps = crate::knots::named(k.name())
                    .map_or("-".to_string(), |x| percent(x.efficiency, 0));
                let (n, sy, h) = if k == S::Long {
                    (
                        "6 lays".to_string(),
                        "6 lays".to_string(),
                        "6 lays".to_string(),
                    )
                } else {
                    (
                        tucks("manila") + " tucks",
                        tucks("polyester") + " tucks",
                        tucks("hmpe") + " tucks",
                    )
                };
                t.row(vec![k.name().to_string(), keeps, n, sy, h]);
            }
            t.render()
        }
        "tar" => {
            let mut t = Table::new(&["tarring", "takes up", "keeps"]);
            for l in crate::tar::Level::ALL {
                t.row(vec![
                    l.name().to_string(),
                    percent(l.take_up(), 0),
                    percent(l.strength_kept(), 0),
                ]);
            }
            t.render()
        }
        "sizes" => {
            let sizes: Vec<String> = crate::select::stock_sizes(sys)
                .iter()
                .map(|&d| sys.size(d))
                .collect();
            format!("{}\n", sizes.join(", "))
        }
        "rules" => {
            let mut t = Table::new(&["rule", "finds"]).text_columns(&[1]);
            for (name, finds) in crate::check::RULES {
                t.row(vec![name.to_string(), finds.to_string()]);
            }
            t.render()
        }
        "units" => {
            let mut t = Table::new(&["kind", "units"]).text_columns(&[1]);
            for d in Dimension::ALL {
                let names: Vec<&str> = units::units_of(d).iter().map(|(n, _)| *n).collect();
                t.row(vec![
                    d.noun()
                        .trim_start_matches("a ")
                        .trim_start_matches("an ")
                        .to_string(),
                    names.join(" "),
                ]);
            }
            t.render()
        }
        other => {
            return Err(Error::Parse {
                what: "a list (run list alone to see them)",
                text: other.to_string(),
            })
        }
    };
    write_out(out, &text)?;
    Ok(0)
}
