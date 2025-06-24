//! Commands for fibres and yarns, and for reading an existing rope.

use super::*;

pub(super) fn fibres_command(sort: &str, only: Option<&str>, out: &mut dyn Write) -> Result<u8> {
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

pub(super) fn fibre_command(name: &str, out: &mut dyn Write) -> Result<u8> {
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

#[derive(clap::Args, Debug)]
pub(super) struct YarnArgs {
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
    /// How much the count varies along the yarn, as 10%, to give the strength at its thin places
    #[arg(long)]
    cv: Option<String>,
}

pub(super) fn yarn_command(a: &YarnArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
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
    if let Some(cv) = &a.cv {
        let t = cv.trim();
        let v: f64 = t
            .strip_suffix('%')
            .ok_or_else(|| Error::spec("give the variation as a percentage, as 10%"))?
            .trim()
            .parse()
            .map_err(|_| Error::Parse {
                what: "a variation",
                text: cv.clone(),
            })?;
        let kept = spun::evenness_factor(v / 100.0)?;
        rows.push((
            "thin places",
            format!(
                "{} at {}, so it breaks at {}",
                sys.show(Dimension::LinearDensity, spun::thinnest(tex, v / 100.0)?),
                percent(kept, 0),
                sys.show(Dimension::Force, y.breaking_force() * kept)
            ),
        ));
    }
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

pub(super) fn measure_command(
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

#[allow(clippy::too_many_arguments)]
pub(super) fn spin_command(
    fibre_name: &str,
    count: &str,
    pace: &str,
    ratio: f64,
    delivery: &str,
    yarns: Option<usize>,
    walk: Option<&str>,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    use crate::spinning::{Frame, Hand};
    let f = fibre::named(fibre_name)?;
    let tex = units::tex(count)?;
    let y = Yarn::new(f, tex, 0.0)?;
    let angle = crate::design::usual_yarn_angle(f, tex)?;
    let twist = spun::twist_for_angle(angle, y.diameter());
    let h = Hand::new(units::read_positive(Dimension::Speed, pace)?, ratio)?;
    let frame = Frame::new(units::read_positive(Dimension::Speed, delivery)?, 0.85)?;
    let (td, m) = (Dimension::Twist, Dimension::Mass);
    let mut rows = vec![
        (
            "yarn",
            format!(
                "{} {}, {} at {}",
                sys.show(Dimension::LinearDensity, tex),
                f.name,
                sys.show(td, twist),
                degrees_text(angle)
            ),
        ),
        (
            "wheel",
            format!(
                "{} rpm with the whirl geared {} to one, walking at {}",
                units::fixed(h.wheel_rpm(twist), 0),
                units::fixed(ratio, 0),
                sys.show(Dimension::Speed, h.pace)
            ),
        ),
        (
            "spins",
            format!(
                "{} of yarn and {} an hour by hand",
                sys.show(Dimension::Length, h.metres_an_hour()),
                sys.show(m, h.kg_an_hour(tex))
            ),
        ),
        (
            "frame",
            format!(
                "flyer at {} rpm, {} an hour",
                units::fixed(frame.flyer_rpm(twist), 0),
                sys.show(m, frame.kg_an_hour(tex))
            ),
        ),
    ];
    if let (Some(n), Some(w)) = (yarns, walk) {
        let w = units::read_positive(Dimension::Length, w)?;
        let frame_hours = n as f64 * w * tex * 1e-6 / frame.kg_an_hour(tex);
        rows.push((
            "for a rope",
            format!(
                "{n} yarns of {}: {} h by hand, {} h on a frame",
                sys.show(Dimension::Length, w),
                units::fixed(h.hours_for(n, w), 1),
                units::fixed(frame_hours, 1)
            ),
        ));
    }
    write_out(out, &table::pairs(&rows))?;
    Ok(0)
}
