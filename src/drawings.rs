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
