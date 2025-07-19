//! Commands for making a rope: its design, the walk, the hooks, tarring and drawings.

use super::*;

pub(super) fn design_command(a: &RopeArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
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

pub(super) fn walk_command(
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

#[derive(clap::Args, Debug)]
pub(super) struct HooksArgs {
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
    /// Also print a tally of the laying in this many even steps, to mark on the walk
    #[arg(long)]
    tally: Option<usize>,
}

pub(super) fn hooks_command(a: &HooksArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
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
    if let Some(steps) = a.tally {
        let mut tt = Table::new(&[
            "laid",
            "top from the sledge",
            "rope behind it",
            "laying turns",
        ]);
        for line in hooks::tally(&t, steps)? {
            tt.row(vec![
                percent(line.share, 0),
                sys.show(l, line.top),
                sys.show(l, line.laid),
                units::fixed(line.turns, 0),
            ]);
        }
        write_out(out, "\n")?;
        write_out(out, &tt.render())?;
    }
    Ok(0)
}

pub(super) fn draw_command(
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

#[allow(clippy::too_many_arguments)]
pub(super) fn tar_command(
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

pub(super) fn top_command(
    a: &RopeArgs,
    laying: &str,
    walk: &str,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    let d = a.design()?;
    let g = &d.geometry;
    let built = crate::strength::breaking_force(&d.rope)?.force;
    let breaking = built.min(crate::strength::guide(
        d.rope.fibre,
        d.rope.construction.kind,
        g.diameter,
    )?);
    let r = crate::top::rig(g, breaking)?;
    let rpm = units::read_positive(Dimension::Rotation, laying)?;
    let pace = crate::top::top_pace(g, rpm)?;
    let w = units::read_positive(Dimension::Length, walk)?;
    let strands = d.rope.construction.kind.strands();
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
            "grooves",
            format!("{strands} of {} mm", units::fixed(r.groove * 1e3, 1)),
        ),
        (
            "top",
            format!(
                "{} mm across the big end, {} mm long",
                units::fixed(r.top * 1e3, 0),
                units::fixed(r.length * 1e3, 0)
            ),
        ),
        (
            "sledge",
            format!(
                "load {} to hold {} on the strands",
                sys.show(Dimension::Mass, r.sledge),
                sys.show(Dimension::Force, r.tension)
            ),
        ),
        (
            "runs",
            format!(
                "{} up the walk at {} rpm, the {} walk in {} min",
                sys.show(Dimension::Speed, pace / 60.0),
                units::fixed(rpm, 0),
                sys.show(Dimension::Length, w),
                units::fixed(w / pace, 0)
            ),
        ),
        (
            "strands run in",
            format!(
                "at {}",
                sys.show(Dimension::Speed, crate::top::groove_speed(g, rpm)? / 60.0)
            ),
        ),
    ];
    write_out(out, &table::pairs(&rows))?;
    Ok(0)
}

pub(super) fn match_command(
    a: &RopeArgs,
    lay: &str,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    let d = units::size(&a.size)?;
    let lay = units::read_positive(Dimension::Length, lay)?;
    let strands = Kind::parse(&a.kind)?.strands();
    let m = crate::measure::measure(strands, d, lay)?;
    let mut new = a.clone();
    new.lay_angle = Some(format!("{}", m.angle.to_degrees()));
    let made = new.design()?;
    let g = &made.geometry;
    let rows = vec![
        (
            "old rope",
            format!(
                "{}, a lay in {} mm, strands at {}",
                sys.size(d),
                units::fixed(lay * 1e3, 0),
                degrees_text(m.angle)
            ),
        ),
        (
            "new rope",
            format!(
                "{}, a lay in {} mm",
                sys.size(g.diameter),
                units::fixed(g.lay_length * 1e3, 0)
            ),
        ),
        (
            "matches",
            format!(
                "size {:+.1}%, lay {:+.1}%",
                made.error() * 100.0,
                (g.lay_length / lay - 1.0) * 100.0
            ),
        ),
    ];
    write_out(out, &table::pairs(&rows))?;
    write_out(out, "\n")?;
    design_command(&new, sys, out)
}

pub(super) fn compare_designs(
    a: &RopeArgs,
    what: &str,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    let mut cases: Vec<(String, RopeArgs)> = Vec::new();
    if what == "kind" {
        for k in Kind::ALL {
            let mut c = a.clone();
            c.kind = k.name().to_string();
            cases.push((k.name().to_string(), c));
        }
    } else {
        for h in Hardness::ALL {
            let mut c = a.clone();
            c.hardness = h.name().to_string();
            cases.push((h.name().to_string(), c));
        }
    }
    let (f, m) = (Dimension::Force, Dimension::Mass);
    let mut t = Table::new(&[
        "",
        "yarns",
        "lay",
        "a 100 m",
        "breaks at",
        "torque",
        "looks",
    ])
    .text_columns(&[6]);
    for (name, c) in &cases {
        let d = match c.design() {
            Ok(d) => d,
            Err(e) => {
                t.row(vec![
                    name.clone(),
                    "-".into(),
                    "-".into(),
                    "-".into(),
                    "-".into(),
                    "-".into(),
                    e.to_string(),
                ]);
                continue;
            }
        };
        let g = &d.geometry;
        let built = crate::strength::breaking_force(&d.rope)?.force;
        let breaking = built.min(crate::strength::guide(
            d.rope.fibre,
            d.rope.construction.kind,
            g.diameter,
        )?);
        let torque = crate::form::torque_factor(&d.rope)?;
        let look = crate::form::looks(crate::form::surface_yarn_degrees(&d.rope));
        t.row(vec![
            name.clone(),
            d.rope.yarns.to_string(),
            format!(
                "{} mm",
                units::fixed(g.cable.map_or(g.lay_length, |c| c.lay) * 1e3, 0)
            ),
            sys.show(m, g.mass * 100.0),
            sys.show(f, breaking),
            units::fixed(torque, 3),
            look.split(':').next().unwrap_or(look).to_string(),
        ]);
    }
    let first = a.design()?;
    write_out(
        out,
        &format!(
            "{} {} compared by {what}\n\n",
            sys.size(first.wanted),
            first.rope.fibre.name
        ),
    )?;
    write_out(out, &t.render())?;
    Ok(0)
}
