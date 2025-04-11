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
