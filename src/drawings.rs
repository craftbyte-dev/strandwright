//! Drawings of a rope: its cross section, its register plate, and its side as it lies.
//!
//! The section is cut square to the rope, scaled to fill the sheet: each strand as a circle on
//! the circle its centre winds round, the yarns inside it where the register plate puts them,
//! and a shroud laid rope's heart. A cable shows its three hawsers, each with its strands.

use std::f64::consts::TAU;

use crate::error::Result;
use crate::packing;
use crate::rope::Rope;
use crate::svg::{Drawing, COLOURS};

const SHEET: f64 = 480.0;

/// A piece of a strand in a side view: its depth towards the eye, its strand and its corners.
type Piece = (f64, usize, [(f64, f64); 4]);

/// Yarn centres inside a strand of a radius, the plate's rings spread to fill it.
fn yarn_centres(yarns: usize, strand_radius: f64) -> Result<Vec<(f64, f64)>> {
    let rings = packing::rings_for(yarns);
    let pitch = if rings > 1 {
        strand_radius / (rings as f64 - 0.5)
    } else {
        0.0
    };
    packing::holes(yarns, pitch.max(1e-12))
}

/// The strands of one three or four strand rope at a centre and scale, drawn in.
fn draw_strands(
    d: &mut Drawing,
    rope: &Rope,
    cx: f64,
    cy: f64,
    scale: f64,
    turn: f64,
) -> Result<()> {
    let g = rope.geometry()?;
    let strands = rope.construction.kind.strands();
    let rs = g.strand_diameter / 2.0 * packing::CLOSING;
    let yarns = yarn_centres(rope.yarns, rs)?;
    let ry = (rs / (packing::rings_for(rope.yarns) as f64 - 0.5).max(1.0) / 2.0).max(rs / 40.0);
    if let Some(h) = g.heart {
        d.circle(cx, cy, h / 2.0 * scale, "#d9c7a3", "#7a6440");
    }
    for k in 0..strands {
        let a = turn + TAU * k as f64 / strands as f64;
        let (sx, sy) = (
            cx + g.lay_radius * a.cos() * scale,
            cy + g.lay_radius * a.sin() * scale,
        );
        d.circle(sx, sy, rs * scale, "#f4ead2", COLOURS[k % COLOURS.len()]);
        for &(x, y) in &yarns {
            d.circle(
                sx + x * scale,
                sy + y * scale,
                ry * scale,
                "#e3cf9f",
                "#a08850",
            );
        }
    }
    Ok(())
}

/// The rope's cross section as an SVG document.
pub fn section(rope: &Rope, title: &str) -> Result<String> {
    let g = rope.geometry()?;
    let mut d = Drawing::new(SHEET, SHEET + 40.0);
    d.text(SHEET / 2.0, 24.0, title, 15.0, "middle");
    let scale = (SHEET - 40.0) / g.diameter;
    let (cx, cy) = (SHEET / 2.0, SHEET / 2.0 + 30.0);
    d.circle(cx, cy, g.diameter / 2.0 * scale, "none", "#bbbbbb");
    match g.cable {
        Some(c) => {
            for k in 0..3 {
                let a = TAU * k as f64 / 3.0 - TAU / 4.0;
                let (hx, hy) = (
                    cx + c.radius * a.cos() * scale,
                    cy + c.radius * a.sin() * scale,
                );
                draw_strands(&mut d, rope, hx, hy, scale, a)?;
            }
        }
        None => draw_strands(&mut d, rope, cx, cy, scale, -TAU / 4.0)?,
    }
    Ok(d.finish())
}

/// The register plate for a strand's yarns as an SVG document, holes at a pitch of one yarn
/// and a half.
pub fn plate(rope: &Rope, title: &str) -> Result<String> {
    let y = rope.yarn();
    let pitch = 1.5 * y.diameter();
    let holes = packing::holes(rope.yarns, pitch)?;
    let rings = packing::rings_for(rope.yarns) as f64;
    let span = 2.0 * (rings + 0.5) * pitch;
    let scale = (SHEET - 60.0) / span;
    let mut d = Drawing::new(SHEET, SHEET + 40.0);
    d.text(SHEET / 2.0, 24.0, title, 15.0, "middle");
    let (cx, cy) = (SHEET / 2.0, SHEET / 2.0 + 30.0);
    d.circle(cx, cy, span / 2.0 * scale, "#eeeeee", "#555555");
    for k in 1..rings as usize {
        d.circle(cx, cy, k as f64 * pitch * scale, "none", "#cccccc");
    }
    for (x, yy) in holes {
        d.circle(
            cx + x * scale,
            cy + yy * scale,
            y.diameter() / 2.0 * scale,
            "#333333",
            "none",
        );
    }
    Ok(d.finish())
}

/// The rope seen from the side over a number of lays, as an SVG document. Each strand is a
/// band following its helix; the parts nearer the eye are painted last, so the rope shows the
/// slope of its lay as a ropemaker sees it.
pub fn side(rope: &Rope, lays: f64, title: &str) -> Result<String> {
    let g = rope.geometry()?;
    let strands = rope.construction.kind.strands();
    let width = 720.0;
    let length = lays.clamp(0.5, 8.0) * g.lay_length;
    let scale = (width - 60.0) / length;
    let height = (g.diameter * scale * 1.6 + 80.0).min(600.0);
    let scale = scale.min((height - 80.0) / (g.diameter * 1.6));
    let mut d = Drawing::new(width, height);
    d.text(width / 2.0, 24.0, title, 15.0, "middle");
    let (x0, cy) = (30.0, height / 2.0 + 15.0);
    let r = g.lay_radius;
    let half = g.strand_diameter / 2.0 * packing::CLOSING;
    // a right laid rope's strands climb to the right as they come towards the eye
    let hand = match rope.construction.lay {
        crate::yarn::Hand::Z => 1.0,
        crate::yarn::Hand::S => -1.0,
    };
    let steps = 240;
    let mut pieces: Vec<Piece> = Vec::new();
    for k in 0..strands {
        let phase = TAU * k as f64 / strands as f64;
        let at = |i: usize| {
            let x = length * i as f64 / steps as f64;
            let a = hand * TAU * x / g.lay_length + phase;
            (x, r * a.sin(), r * a.cos())
        };
        for i in 0..steps {
            let (xa, ya, za) = at(i);
            let (xb, yb, zb) = at(i + 1);
            let quad = [
                (x0 + xa * scale, cy + (ya - half) * scale),
                (x0 + xb * scale, cy + (yb - half) * scale),
                (x0 + xb * scale, cy + (yb + half) * scale),
                (x0 + xa * scale, cy + (ya + half) * scale),
            ];
            pieces.push(((za + zb) / 2.0, k, quad));
        }
    }
    pieces.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (z, k, quad) in pieces {
        let light = 0.45 + 0.55 * ((z / r.max(1e-12)) + 1.0) / 2.0;
        d.shape(
            &quad,
            COLOURS[k % COLOURS.len()],
            "none",
            light.clamp(0.2, 1.0),
        );
    }
    let ruler = g.lay_length * scale;
    d.line(x0, height - 18.0, x0 + ruler, height - 18.0, "#444444", 2.0);
    d.text(x0 + ruler / 2.0, height - 24.0, "one lay", 11.0, "middle");
    Ok(d.finish())
}

/// One bar of a schedule chart: its label, when it starts and ends in working hours, and
/// whether it is late.
pub struct Bar {
    pub label: String,
    pub start: f64,
    pub end: f64,
    pub late: bool,
}

/// The work schedule as bars against working hours, each run a row, a mark at each working
/// day's end, late runs in red.
pub fn schedule_chart(title: &str, bars: &[Bar], day_hours: f64) -> String {
    let width = 760.0;
    let left = 230.0;
    let row = 26.0;
    let height = 70.0 + row * bars.len() as f64 + 30.0;
    let end = bars.iter().map(|b| b.end).fold(day_hours, f64::max);
    let days = (end / day_hours).ceil().max(1.0);
    let px = |h: f64| left + h / (days * day_hours) * (width - left - 20.0);
    let mut d = Drawing::new(width, height);
    d.text(width / 2.0, 24.0, title, 15.0, "middle");
    let top = 50.0;
    let bottom = top + row * bars.len() as f64;
    for k in 0..=days as usize {
        let x = px(k as f64 * day_hours);
        d.line(x, top - 6.0, x, bottom, "#dddddd", 1.0);
        if k < days as usize {
            d.text(
                x + 4.0,
                top - 10.0,
                &format!("day {}", k + 1),
                10.0,
                "start",
            );
        }
    }
    for (i, b) in bars.iter().enumerate() {
        let y = top + row * i as f64;
        d.text(left - 8.0, y + row * 0.65, &b.label, 11.0, "end");
        let fill = if b.late {
            "#b03030"
        } else {
            COLOURS[i % COLOURS.len()]
        };
        d.rect(
            px(b.start),
            y + 4.0,
            (px(b.end) - px(b.start)).max(1.0),
            row - 8.0,
            fill,
            "none",
        );
    }
    d.text(
        left,
        height - 10.0,
        "working hours from the start",
        11.0,
        "start",
    );
    d.finish()
}

/// The runs laid out along the walk, as an SVG document: each run a bar the walk's length,
/// its ropes in turn from the head, the waste at each end in grey and the walk left over in
/// white. A run longer than the walk runs off the end in red.
pub fn walk_layout(title: &str, runs: &[crate::plan::Run], walk: &crate::walk::Walk) -> String {
    let width = 760.0;
    let left = 60.0;
    let row = 30.0;
    let height = 80.0 + row * runs.len() as f64;
    let longest = runs.iter().map(|r| r.drawn).fold(walk.length, f64::max);
    let scale = (width - left - 30.0) / longest;
    let mut d = Drawing::new(width, height);
    d.text(width / 2.0, 24.0, title, 15.0, "middle");
    let top = 46.0;
    let end = left + walk.length * scale;
    d.line(
        end,
        top - 8.0,
        end,
        top + row * runs.len() as f64,
        "#444444",
        1.5,
    );
    d.text(end, top - 12.0, "foot of the walk", 10.0, "end");
    for (i, run) in runs.iter().enumerate() {
        let y = top + row * i as f64 + 5.0;
        let h = row - 10.0;
        d.text(left - 8.0, y + h * 0.75, &format!("{}", i + 1), 11.0, "end");
        d.rect(left, y, walk.length * scale, h, "#ffffff", "#bbbbbb");
        let drawn_per_rope = (run.drawn - 2.0 * walk.end_waste) / run.rope.max(1e-9);
        let mut x = left;
        d.rect(x, y, walk.end_waste * scale, h, "#cccccc", "none");
        x += walk.end_waste * scale;
        for (k, p) in run.pieces.iter().enumerate() {
            let w = p.cut * drawn_per_rope * scale;
            let fill = if run.too_long(walk) {
                "#b03030"
            } else {
                COLOURS[k % COLOURS.len()]
            };
            d.rect(x, y, w, h, fill, "#ffffff");
            if w > 40.0 {
                d.text(
                    x + w / 2.0,
                    y + h * 0.7,
                    &format!("{}/{}", p.order, p.number),
                    10.0,
                    "middle",
                );
            }
            x += w + crate::plan::CUT_ALLOWANCE * drawn_per_rope * scale;
        }
        d.rect(
            left + (run.drawn - walk.end_waste) * scale,
            y,
            walk.end_waste * scale,
            h,
            "#cccccc",
            "none",
        );
    }
    d.finish()
}

/// A coil seen from above, as an SVG document: the former, a ring for each layer of rope out
/// to the coil's outside, and the coil's size written under it.
pub fn coil(c: &crate::winding::Coil, rope: f64, title: &str) -> String {
    let mut d = Drawing::new(SHEET, SHEET + 40.0);
    d.text(SHEET / 2.0, 24.0, title, 15.0, "middle");
    let scale = (SHEET - 60.0) / c.outside;
    let (cx, cy) = (SHEET / 2.0, SHEET / 2.0 + 20.0);
    d.circle(cx, cy, c.outside / 2.0 * scale, "#f4ead2", "#7a6440");
    let layers = ((c.outside - c.inside) / (2.0 * rope)).floor().max(1.0) as usize;
    let step = (c.outside - c.inside) / 2.0 / layers as f64;
    for k in 0..layers {
        let r = c.inside / 2.0 + step * (k as f64 + 0.5);
        d.circle(cx, cy, r * scale, "none", "#c8b080");
    }
    d.circle(cx, cy, c.inside / 2.0 * scale, "#ffffff", "#7a6440");
    d.text(
        SHEET / 2.0,
        SHEET + 30.0,
        &format!(
            "{} mm across, {} mm inside, {} mm high",
            (c.outside * 1e3).round(),
            (c.inside * 1e3).round(),
            (c.height * 1e3).round()
        ),
        12.0,
        "middle",
    );
    d.finish()
}
