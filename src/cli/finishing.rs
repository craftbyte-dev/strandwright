//! Commands for finishing a rope: splices, coils and reels.

use super::*;

#[derive(clap::Args, Debug)]
pub(super) struct SpliceArgs {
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

pub(super) fn splice_command(a: &SpliceArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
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

pub(super) fn coil_command(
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
pub(super) fn reel_command(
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

pub(super) fn breaks_command(
    path: &std::path::Path,
    minimum: Option<&str>,
    rope: Option<&RopeArgs>,
    svg: Option<&std::path::Path>,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    use crate::breaks::{self, Place, Summary, Weibull};
    let tests = breaks::read(path)?;
    let f = Dimension::Force;
    let mut t = Table::new(&["broke", "samples", "mean", "spread", "least", "most"]);
    for place in [Place::Free, Place::Jaw, Place::Splice] {
        if let Some(s) = Summary::of(&breaks::loads_at(&tests, place)) {
            t.row(vec![
                place.name().to_string(),
                s.count.to_string(),
                sys.show(f, s.mean),
                percent(s.cv(), 1),
                sys.show(f, s.least),
                sys.show(f, s.most),
            ]);
        }
    }
    write_out(
        out,
        &format!("{} samples from {}\n\n", tests.len(), path.display()),
    )?;
    write_out(out, &t.render())?;
    let mut rows = Vec::new();
    if let Some(c) = breaks::characteristic(&tests) {
        rows.push((
            "characteristic",
            format!(
                "{} (one in twenty weaker, at 95% confidence)",
                sys.show(f, c)
            ),
        ));
    }
    let free = breaks::loads_at(&tests, Place::Free);
    if let Some(p) = svg {
        let chart = breaks::weibull_chart(&format!("breaks from {}", path.display()), &free)?;
        crate::svg::save(p, &chart)?;
    }
    if let Ok(w) = Weibull::fit(&free) {
        rows.push((
            "weibull",
            format!(
                "shape {}, scale {}, fit {}",
                units::fixed(w.shape, 1),
                sys.show(f, w.scale),
                units::fixed(w.fit, 3)
            ),
        ));
        rows.push((
            "one in a hundred",
            format!("breaks below {}", sys.show(f, w.quantile(0.01))),
        ));
    }
    let stretches: Vec<f64> = tests.iter().filter_map(|t| t.stretch).collect();
    if let Some(s) = Summary::of(&stretches) {
        rows.push((
            "stretch at break",
            format!("{} on average", percent(s.mean, 1)),
        ));
    }
    for o in breaks::outliers(&tests) {
        rows.push((
            "look again at",
            format!("{}, {} is far from the rest", o.sample, sys.show(f, o.load)),
        ));
    }
    let wanted = match (minimum, rope) {
        (Some(m), _) => Some((
            units::read_positive(f, m)?,
            "the stated minimum".to_string(),
        )),
        (None, Some(a)) => {
            let d = a.design()?;
            let built = crate::strength::breaking_force(&d.rope)?.force;
            let guide = crate::strength::guide(
                d.rope.fibre,
                d.rope.construction.kind,
                d.geometry.diameter,
            )?;
            Some((
                built.min(guide),
                format!(
                    "a {} {} {}",
                    sys.size(d.geometry.diameter),
                    d.rope.fibre.name,
                    d.rope.construction.kind.name()
                ),
            ))
        }
        (None, None) => None,
    };
    let mut code = 0;
    if let Some((min, what)) = wanted {
        let v = breaks::verdict(&tests, min);
        let text = if v.passes() {
            format!("meets {} for {what}", sys.show(f, min))
        } else {
            code = 3;
            let mut why = Vec::new();
            if !v.every_break {
                why.push(format!("{} broke below it", v.short.join(", ")));
            }
            if v.characteristic == Some(false) {
                why.push("the characteristic strength is below it".to_string());
            }
            format!(
                "falls short of {} for {what}: {}",
                sys.show(f, min),
                why.join("; ")
            )
        };
        rows.push(("verdict", text));
    }
    write_out(out, "\n")?;
    write_out(out, &table::pairs(&rows))?;
    Ok(code)
}

pub(super) fn log_command(
    path: &std::path::Path,
    on: Option<&str>,
    rope: Option<&str>,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    use crate::{date::Date, log};
    let ropes = log::read(path)?;
    let on = on.map(Date::parse).transpose()?;
    let day = |r: &log::InService| on.or(r.last_inspected()).unwrap_or(r.made);
    if let Some(id) = rope {
        let r = ropes
            .iter()
            .find(|r| r.id == id)
            .ok_or_else(|| Error::spec(format!("no rope {id} in the log")))?;
        let a = r.assess(day(r))?;
        let f = Dimension::Force;
        let rows = vec![
            (
                "rope",
                format!(
                    "{} {} {} {}",
                    r.id,
                    sys.size(r.spec.diameter),
                    r.spec.fibre.name,
                    r.spec.construction.kind.name()
                ),
            ),
            (
                "works",
                format!("{} ({}, {})", r.place, r.use_.name, r.exposure.name()),
            ),
            (
                "made",
                format!(
                    "{}, {} years before {}",
                    r.made,
                    units::fixed(a.years, 1),
                    a.on
                ),
            ),
            (
                "strength",
                format!(
                    "{} new, {} now ({})",
                    sys.show(f, a.new),
                    sys.show(f, a.now),
                    percent(a.share(), 0)
                ),
            ),
            (
                "verdict",
                format!(
                    "{}{}",
                    a.verdict.word(),
                    if a.reasons.is_empty() {
                        String::new()
                    } else {
                        format!(": {}", a.reasons.join("; "))
                    }
                ),
            ),
        ];
        write_out(out, &table::pairs(&rows))?;
        if !r.inspections.is_empty() {
            let mut t = Table::new(&["inspected", "wear", "broken", "note"]).text_columns(&[3]);
            for i in &r.inspections {
                let mut note = i.note.clone();
                if i.rot {
                    note = format!("rot. {note}");
                }
                if i.glazed {
                    note = format!("glazed. {note}");
                }
                t.row(vec![
                    i.date.to_string(),
                    percent(i.wear, 0),
                    i.broken.to_string(),
                    note.trim().to_string(),
                ]);
            }
            write_out(out, "\n")?;
            write_out(out, &t.render())?;
        }
        return Ok(if a.verdict == log::Verdict::Discard {
            3
        } else {
            0
        });
    }
    let mut t = Table::new(&[
        "rope",
        "size",
        "works",
        "years",
        "inspected",
        "strength",
        "verdict",
        "why",
    ])
    .text_columns(&[1, 2, 6, 7]);
    let mut discard = 0;
    for r in &ropes {
        let a = r.assess(day(r))?;
        if a.verdict == log::Verdict::Discard {
            discard += 1;
        }
        t.row(vec![
            r.id.clone(),
            format!("{} {}", sys.size(r.spec.diameter), r.spec.fibre.name),
            r.place.clone(),
            units::fixed(a.years, 1),
            r.last_inspected()
                .map_or("never".to_string(), |d| d.to_string()),
            percent(a.share(), 0),
            a.verdict.word().to_string(),
            a.reasons.join("; "),
        ]);
    }
    write_out(out, &t.render())?;
    if discard > 0 {
        write_out(out, &format!("\n{discard} ropes to cut up\n"))?;
        return Ok(3);
    }
    Ok(0)
}

pub(super) fn grommet_command(
    a: &RopeArgs,
    inside: &str,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    let d = a.design()?;
    let g = &d.geometry;
    let l = Dimension::Length;
    let r = crate::grommet::grommet(g, units::read_positive(l, inside)?)?;
    let built = crate::strength::breaking_force(&d.rope)?.force;
    let breaking = built.min(crate::strength::guide(
        d.rope.fibre,
        d.rope.construction.kind,
        g.diameter,
    )?);
    let rows = vec![
        (
            "grommet",
            format!(
                "{} inside, laid from {} {} {}",
                sys.show(l, r.inside),
                sys.size(g.diameter),
                d.rope.fibre.name,
                d.rope.construction.kind.name()
            ),
        ),
        (
            "round",
            format!("{} along the rope's centre", sys.show(l, r.round)),
        ),
        (
            "strand",
            format!("{}, three times round and two tails", sys.show(l, r.strand)),
        ),
        (
            "cut",
            format!("{} of rope to unlay the strand from", sys.show(l, r.rope)),
        ),
        (
            "breaks at",
            format!(
                "{}, two parts less the join",
                sys.show(Dimension::Force, r.breaking_force(breaking))
            ),
        ),
    ];
    write_out(out, &table::pairs(&rows))?;
    Ok(0)
}

pub(super) fn serve_command(
    a: &RopeArgs,
    length: &str,
    strip: &str,
    marline: &str,
    twine: &str,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    let d = a.design()?;
    let g = &d.geometry;
    let l = Dimension::Length;
    let strands = d.rope.construction.kind.strands();
    let s = crate::serving::serve(
        units::read_positive(l, length)?,
        g.diameter,
        strands,
        g.lay_take_up,
        units::read_positive(l, strip)?,
        units::read_positive(l, marline)?,
    )?;
    let whip = crate::serving::whipping(g.diameter, units::read_positive(l, twine)?)?;
    let rows = vec![
        (
            "rope",
            format!(
                "{} of {} {} {}",
                sys.show(l, s.length),
                sys.size(g.diameter),
                d.rope.fibre.name,
                d.rope.construction.kind.name()
            ),
        ),
        (
            "worming",
            format!(
                "{} of small stuff, one in each of the {strands} lays",
                sys.show(l, s.worming)
            ),
        ),
        (
            "parcelling",
            format!(
                "{} of strip, half lapped with the lay",
                sys.show(l, s.parcelling)
            ),
        ),
        (
            "serving",
            format!(
                "{} of marline, {} turns against the lay",
                sys.show(l, s.marline),
                units::fixed(s.turns, 0)
            ),
        ),
        (
            "whipping",
            format!("{} of twine for each end", sys.show(l, whip)),
        ),
    ];
    write_out(out, &table::pairs(&rows))?;
    Ok(0)
}

pub(super) fn due_command(path: &std::path::Path, by: &str, out: &mut dyn Write) -> Result<u8> {
    use crate::{date::Date, log};
    let by = Date::parse(by)?;
    let mut t = Table::new(&["rope", "works", "last", "next", ""]).text_columns(&[1, 4]);
    let mut overdue = 0;
    let mut due = 0;
    for r in log::read(path)? {
        let a = r.assess(r.last_inspected().unwrap_or(r.made))?;
        let next = r.next_inspection(&a);
        if next > by {
            continue;
        }
        due += 1;
        let mark = if a.verdict == log::Verdict::Discard {
            overdue += 1;
            "cut it up".to_string()
        } else if next < by {
            overdue += 1;
            format!("{} days overdue", next.days_until(&by))
        } else {
            "due".to_string()
        };
        t.row(vec![
            r.id.clone(),
            r.place.clone(),
            r.last_inspected()
                .map_or("never".to_string(), |d| d.to_string()),
            next.to_string(),
            mark,
        ]);
    }
    if due == 0 {
        write_out(out, &format!("no rope is due for inspection by {by}\n"))?;
        return Ok(0);
    }
    write_out(out, &t.render())?;
    write_out(
        out,
        &format!("\n{due} ropes due by {by}, {overdue} overdue\n"),
    )?;
    Ok(if overdue > 0 { 3 } else { 0 })
}

pub(super) fn compare_breaks(
    first: &std::path::Path,
    second: &std::path::Path,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    use crate::breaks::{self, Place, Summary};
    let a = breaks::read(first)?;
    let b = breaks::read(second)?;
    let c = breaks::compare(&a, &b)?;
    let f = Dimension::Force;
    let mean =
        |t: &[breaks::Test]| Summary::of(&breaks::loads_at(t, Place::Free)).map_or(0.0, |s| s.mean);
    let verdict = if c.p < 0.05 {
        if c.difference > 0.0 {
            "the second is stronger, and not by chance"
        } else {
            "the second is weaker, and not by chance"
        }
    } else {
        "no difference the tests can tell from chance"
    };
    let rows = vec![
        (
            "first",
            format!(
                "{}, mean of the free breaks {}",
                first.display(),
                sys.show(f, mean(&a))
            ),
        ),
        (
            "second",
            format!(
                "{}, mean of the free breaks {}",
                second.display(),
                sys.show(f, mean(&b))
            ),
        ),
        (
            "difference",
            format!(
                "{}{}",
                if c.difference >= 0.0 { "+" } else { "-" },
                sys.show(f, c.difference.abs())
            ),
        ),
        (
            "welch t",
            format!(
                "{} on {} degrees of freedom, p {}",
                units::fixed(c.t, 2),
                units::fixed(c.df, 1),
                units::fixed(c.p, 3)
            ),
        ),
        ("so", verdict.to_string()),
    ];
    write_out(out, &table::pairs(&rows))?;
    Ok(0)
}
