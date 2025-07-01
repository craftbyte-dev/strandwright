//! Commands for what a rope holds: strength, stretch, knots, choosing a size, braids.

use super::*;

#[derive(clap::Args, Debug)]
pub(super) struct StrengthArgs {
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
    /// A pin or sheave the rope is bent round under load, by its diameter
    #[arg(long)]
    pin: Option<String>,
    /// How much the yarn's count varies, as 10%, for the strength at its thin places
    #[arg(long)]
    cv: Option<String>,
}

pub(super) fn strength_command(a: &StrengthArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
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
    if let Some(cv) = &a.cv {
        let v = units::percent(cv)? * 100.0;
        let kept = spun::evenness_factor(v / 100.0)?;
        now *= kept;
        extra.push((format!("yarn count varying {v}%"), percent(kept, 0)));
    }
    if let Some(p) = &a.pin {
        let pin = units::read_positive(Dimension::Length, p)?;
        let kept = crate::knots::bend_efficiency(pin, g.diameter)?;
        now *= kept;
        extra.push((
            format!(
                "bent round a {} mm pin, {} rope diameters",
                units::fixed(pin * 1e3, 0),
                units::fixed(pin / g.diameter, 1)
            ),
            percent(kept, 0),
        ));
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

pub(super) fn knots_command(out: &mut dyn Write) -> Result<u8> {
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

#[derive(clap::Args, Debug)]
pub(super) struct StretchArgs {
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

pub(super) fn stretch_command(a: &StretchArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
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

#[allow(clippy::too_many_arguments)]
pub(super) fn size_command(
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

pub(super) fn compare_command(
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

pub(super) fn braid_command(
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
