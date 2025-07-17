//! Designs and order books as JSON, for other programs to read. Every quantity is in the
//! crate's own units, named in the key: metres, kilograms a metre, newtons, tex and degrees.

use serde_json::{json, Value};

use crate::book::Book;
use crate::design::Design;
use crate::error::Result;

/// Round to a number of significant figures, so the JSON does not carry float noise.
fn sig(v: f64, figures: i32) -> f64 {
    if v == 0.0 || !v.is_finite() {
        return v;
    }
    let scale = 10f64.powi(figures - 1 - v.abs().log10().floor() as i32);
    (v * scale).round() / scale
}

/// A design as JSON.
pub fn design(d: &Design) -> Result<Value> {
    let r = &d.rope;
    let g = &d.geometry;
    let s = crate::strength::breaking_force(r)?;
    let guide = crate::strength::guide(r.fibre, r.construction.kind, g.diameter)?;
    let hands: Vec<&str> = r.construction.hands().iter().map(|h| h.letter()).collect();
    Ok(json!({
        "fibre": r.fibre.name,
        "construction": r.construction.kind.name(),
        "hands": hands,
        "wanted_m": sig(d.wanted, 6),
        "diameter_m": sig(g.diameter, 6),
        "yarn": {
            "tex": sig(r.yarn_tex, 6),
            "twist_tpm": sig(g.yarn_twist, 5),
            "angle_deg": sig(r.angles.yarn.to_degrees(), 4),
        },
        "strand": {
            "yarns": r.yarns,
            "diameter_m": sig(g.strand_diameter, 6),
            "twist_tpm": sig(g.strand_twist, 5),
            "angle_deg": sig(r.angles.strand.to_degrees(), 4),
        },
        "lay": {
            "angle_deg": sig(r.angles.lay.to_degrees(), 4),
            "length_m": sig(g.lay_length, 5),
        },
        "heart_m": g.heart.map(|h| sig(h, 5)),
        "cable": g.cable.map(|c| json!({"lay_m": sig(c.lay, 5), "diameter_m": sig(c.diameter, 6)})),
        "mass_kg_per_m": sig(g.mass, 5),
        "breaking_n": sig(s.force.min(guide), 5),
        "built_up_n": sig(s.force, 5),
        "guide_n": sig(guide, 5),
    }))
}

/// An order book as JSON: the ropery and each order with its design.
pub fn book(b: &Book) -> Result<Value> {
    let r = &b.ropery;
    let mut orders = Vec::new();
    for o in &b.orders {
        let ends: Vec<&str> = o.ends.iter().map(|k| k.name()).collect();
        orders.push(json!({
            "id": o.id,
            "customer": o.customer,
            "length_m": sig(o.length, 6),
            "count": o.count,
            "due": o.due.map(|d| d.to_string()),
            "tarred": o.tar.map(|t| t.name()),
            "ends": ends,
            "design": design(&o.design()?)?,
        }));
    }
    let stock: Vec<Value> = b
        .stock
        .iter()
        .map(|s| json!({"fibre": s.fibre.name, "held_kg": sig(s.held, 6), "price": s.price}))
        .collect();
    Ok(json!({
        "ropery": {
            "name": r.name,
            "walk_m": sig(r.walk.length, 6),
            "crew": r.crew,
            "currency": r.currency,
            "start": r.start.map(|d| d.to_string()),
        },
        "stock": stock,
        "fibres": b.fibres.iter().map(|f| json!({
            "name": f.name,
            "tenacity_n_per_tex": f.tenacity,
            "elongation": f.elongation,
            "guide_n_per_mm2": f.guide,
        })).collect::<Vec<Value>>(),
        "orders": orders,
    }))
}

/// The plan of a book as JSON: every run with its pieces, and the fibre each fibre needs.
pub fn plan(b: &Book) -> Result<Value> {
    let runs = crate::plan::runs(b)?;
    let list: Vec<Value> = runs
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let pieces: Vec<Value> = r
                .pieces
                .iter()
                .map(|p| json!({"order": p.order, "rope": p.number, "cut_m": sig(p.cut, 6)}))
                .collect();
            json!({
                "run": i + 1,
                "fibre": r.design.rope.fibre.name,
                "diameter_m": sig(r.design.geometry.diameter, 6),
                "laid_m": sig(r.rope, 6),
                "drawn_m": sig(r.drawn, 6),
                "too_long": r.too_long(&b.ropery.walk),
                "pieces": pieces,
            })
        })
        .collect();
    let needs: Vec<Value> = crate::plan::needs(b, &runs)
        .iter()
        .map(|n| {
            json!({
                "fibre": n.fibre.name,
                "yarn_kg": sig(n.yarn, 5),
                "fibre_kg": sig(n.fibre_mass, 5),
                "held_kg": sig(n.held, 6),
                "to_buy_kg": sig(n.short(), 5),
            })
        })
        .collect();
    Ok(json!({"walk_m": sig(b.ropery.walk.length, 6), "runs": list, "fibre": needs}))
}

/// The schedule of a book from a start as JSON, run by run in the order they are laid.
pub fn schedule(b: &Book, from: Option<crate::date::Date>) -> Result<Value> {
    let runs = crate::plan::runs(b)?;
    let slots = crate::schedule::schedule(b, &runs, from)?;
    let list: Vec<Value> = slots
        .iter()
        .map(|s| {
            json!({
                "run": s.run + 1,
                "orders": runs[s.run].orders(),
                "spinning_h": sig(s.work.spinning, 4),
                "walk_h": sig(s.work.walk(), 4),
                "starts": s.start_date.to_string(),
                "done": s.end_date.to_string(),
                "due": s.due.map(|d| d.to_string()),
                "days_late": s.late(),
            })
        })
        .collect();
    Ok(json!({"slots": list}))
}

/// The fibre catalogue as JSON, in the crate's units.
pub fn fibres() -> Value {
    let list: Vec<Value> = crate::fibre::all()
        .map(|f| {
            json!({
                "name": f.name,
                "aliases": f.aliases,
                "natural": f.is_staple(),
                "density_kg_m3": f.density,
                "tenacity_n_per_tex": f.tenacity,
                "wet_factor": f.wet,
                "elongation": f.elongation,
                "regain": f.regain,
                "staple_m": f.staple,
                "floats": f.floats,
                "melts_c": f.melts,
                "sunlight": f.sunlight.word(),
                "rot": f.rot.word(),
                "wear": f.wear.word(),
                "guide_n_per_mm2": f.guide,
            })
        })
        .collect();
    json!({"fibres": list})
}

/// The knots and splices, and the uses with their factors, as JSON.
pub fn knots() -> Value {
    let ends: Vec<Value> = crate::knots::all()
        .iter()
        .map(|t| json!({"name": t.name, "keeps": t.efficiency, "splice": t.splice}))
        .collect();
    let uses: Vec<Value> = crate::knots::uses()
        .iter()
        .map(|u| json!({"name": u.name, "factor": u.factor}))
        .collect();
    json!({"ends": ends, "uses": uses})
}

/// What the check finds in a book, as JSON: every finding, faults first, and the counts.
pub fn findings(b: &Book) -> Result<Value> {
    let found = crate::check::check(b)?;
    let faults = found
        .iter()
        .filter(|f| f.severity == crate::check::Severity::Fault)
        .count();
    let list: Vec<Value> = found
        .iter()
        .map(|f| {
            json!({
                "severity": f.severity.word(),
                "order": f.order,
                "rule": f.rule,
                "message": f.message,
            })
        })
        .collect();
    Ok(json!({"faults": faults, "warnings": found.len() - faults, "findings": list}))
}
