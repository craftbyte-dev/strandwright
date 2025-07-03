//! Commands that judge a rope already made: what water does to it, and what its weight says.

use super::*;

pub(super) fn wet_command(
    a: &RopeArgs,
    length: &str,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    let d = a.design()?;
    let g = &d.geometry;
    let l = Dimension::Length;
    let length = units::read_positive(l, length)?;
    let s = crate::wet::soak(&d.rope, g)?;
    let head = format!(
        "{} of {} {} {}",
        sys.show(l, length),
        sys.size(g.diameter),
        d.rope.fibre.name,
        d.rope.construction.kind.name()
    );
    if s.shrink.abs() < 1e-9 {
        write_out(
            out,
            &format!(
                "{head}: no change wet; {} does not swell\n",
                d.rope.fibre.name
            ),
        )?;
        return Ok(0);
    }
    let rows = vec![
        ("rope", head),
        (
            "draws up",
            format!(
                "{} ({}), to {}",
                sys.show(l, length * s.shrink),
                percent(s.shrink, 1),
                sys.show(l, length * (1.0 - s.shrink))
            ),
        ),
        ("swells to", sys.size(s.diameter)),
        (
            "lay steepens",
            format!(
                "from {} to {}",
                degrees_text(d.rope.angles.lay),
                degrees_text(s.lay_angle)
            ),
        ),
        (
            "so",
            "slack off a taut rope before rain, or it pulls on whatever it is made fast to"
                .to_string(),
        ),
    ];
    write_out(out, &table::pairs(&rows))?;
    Ok(0)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn weigh_command(
    fibre_name: &str,
    mass: &str,
    length: Option<&str>,
    size: Option<&str>,
    kind: &str,
    hardness: &str,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    let f = fibre::named(fibre_name)?;
    let kind = Kind::parse(kind)?;
    let hardness = Hardness::parse(hardness)?;
    let (l, m) = (Dimension::Length, Dimension::Mass);
    // a weight given for a length, as 38 kg/100m or 2 lb/fathom, is a size on its own
    if let Ok(tex) = units::read_positive(Dimension::LinearDensity, mass) {
        let per = tex * 1e-6;
        let d = crate::select::size_for_weight(f, kind, hardness, per)?;
        let rows = vec![
            ("weighs", format!("{} a 100 m", sys.show(m, per * 100.0))),
            (
                "size",
                format!(
                    "{} {} {}, nearest stock {}",
                    sys.size(d),
                    hardness.name(),
                    kind.name(),
                    sys.size(crate::select::nearest_stock(d, sys))
                ),
            ),
        ];
        write_out(out, &table::pairs(&rows))?;
        return Ok(0);
    }
    let mass = units::read_positive(Dimension::Mass, mass)?;
    match (length, size) {
        (Some(len), _) => {
            let len = units::read_positive(l, len)?;
            let d = crate::select::size_for_weight(f, kind, hardness, mass / len)?;
            let stock = crate::select::nearest_stock(d, sys);
            let rows = vec![
                (
                    "weighed",
                    format!(
                        "{} of {} in {}",
                        sys.show(l, len),
                        f.name,
                        sys.show(m, mass)
                    ),
                ),
                ("so", format!("{} a 100 m", sys.show(m, mass / len * 100.0))),
                (
                    "size",
                    format!(
                        "{} {} {}, nearest stock {}",
                        sys.size(d),
                        hardness.name(),
                        kind.name(),
                        sys.size(stock)
                    ),
                ),
            ];
            write_out(out, &table::pairs(&rows))?;
        }
        (None, Some(s)) => {
            let mut spec = Spec::new(kind, f, units::size(s)?)?;
            spec.hardness = hardness;
            let g = crate::design::design(&spec)?.geometry;
            let rows = vec![
                (
                    "rope",
                    format!(
                        "{} {} {}, {} a 100 m",
                        sys.size(g.diameter),
                        f.name,
                        kind.name(),
                        sys.show(m, g.mass * 100.0)
                    ),
                ),
                (
                    "holds",
                    format!("{} in {}", sys.show(l, mass / g.mass), sys.show(m, mass)),
                ),
            ];
            write_out(out, &table::pairs(&rows))?;
        }
        (None, None) => {
            return Err(Error::spec(
                "give the --length weighed, or the rope's --size",
            ))
        }
    }
    Ok(0)
}

pub(super) fn identify_command(
    size: &str,
    weight: &str,
    floats: Option<bool>,
    kind: &str,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    let d = units::size(size)?;
    let per = units::read_positive(Dimension::LinearDensity, weight)? * 1e-6;
    let list = crate::select::identify(d, per, Kind::parse(kind)?, floats)?;
    let m = Dimension::Mass;
    let mut t = Table::new(&["fibre", "would weigh", "off by", ""]).text_columns(&[3]);
    for (i, l) in list.iter().take(6).enumerate() {
        let mark = if i == 0 && l.off.abs() < 0.1 {
            "most likely"
        } else {
            ""
        };
        t.row(vec![
            l.fibre.name.to_string(),
            format!("{} a 100 m", sys.show(m, l.expected * 100.0)),
            format!("{:+.0}%", l.off * 100.0),
            mark.to_string(),
        ]);
    }
    write_out(
        out,
        &format!(
            "a {} rope weighing {} a 100 m\n\n",
            sys.size(d),
            sys.show(m, per * 100.0)
        ),
    )?;
    write_out(out, &t.render())?;
    if floats.is_none() {
        write_out(
            out,
            "\ndrop a piece in water and give --floats or --sinks to narrow it down\n",
        )?;
    }
    Ok(0)
}
