//! Rules about making each rope: the walk it needs, its yarns and its size.

use super::{Finding, Severity};
use crate::book::Book;
use crate::error::Result;
use crate::plan::Run;

/// Fewest yarns a strand forms round with.
pub const FEWEST_YARNS: usize = 7;
/// Most yarns a register plate is drilled for.
pub const MOST_YARNS: usize = 400;
/// How far a rope may come out from its ordered size before it is worth a word.
pub const SIZE_TOLERANCE: f64 = 0.03;

/// Rules that look at each run of the plan: one finding an order, however many of its ropes
/// are too long.
pub(super) fn walk_rules(book: &Book, runs: &[Run], found: &mut Vec<Finding>) {
    let mut over: Vec<(&str, usize, f64)> = Vec::new();
    for run in runs.iter().filter(|r| r.too_long(&book.ropery.walk)) {
        for id in run.orders() {
            let ropes = run.pieces.iter().filter(|p| p.order == id).count();
            match over.iter_mut().find(|o| o.0 == id) {
                Some(o) => {
                    o.1 += ropes;
                    o.2 = o.2.max(run.drawn);
                }
                None => over.push((id, ropes, run.drawn)),
            }
        }
    }
    for (id, ropes, drawn) in over {
        let what = if ropes == 1 {
            "a rope needs".to_string()
        } else {
            format!("{ropes} ropes need")
        };
        found.push(Finding::new(
            Severity::Fault,
            Some(id),
            "walk",
            format!(
                "{what} {drawn:.0} m of walk and {} has {:.0} m; split it, or make it as a long splice of two",
                book.ropery.name, book.ropery.walk.length
            ),
        ));
    }
}

/// Rules that look at each order's design.
pub(super) fn design_rules(book: &Book, found: &mut Vec<Finding>) -> Result<()> {
    for o in &book.orders {
        let d = o.design()?;
        let id = Some(o.id.as_str());
        if d.rope.yarns < FEWEST_YARNS {
            found.push(Finding::new(
                Severity::Fault,
                id,
                "yarns",
                format!(
                    "{} yarns a strand will not form a round strand; spin a finer yarn",
                    d.rope.yarns
                ),
            ));
        } else if d.rope.yarns > MOST_YARNS {
            found.push(Finding::new(
                Severity::Warning,
                id,
                "yarns",
                format!(
                    "{} yarns a strand is more than a plate is drilled for; spin a coarser yarn",
                    d.rope.yarns
                ),
            ));
        }
        if d.error().abs() > SIZE_TOLERANCE {
            found.push(Finding::new(
                Severity::Warning,
                id,
                "size",
                format!(
                    "the rope comes out {:+.1}% from its ordered size with whole yarns",
                    d.error() * 100.0
                ),
            ));
        }
    }
    Ok(())
}
