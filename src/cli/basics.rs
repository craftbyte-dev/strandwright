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
