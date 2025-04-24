//! Checking an order book before the walk is set up: anything that cannot be made as ordered,
//! and anything a ropemaker would want to look at first.
//!
//! A fault means the order cannot be made as it stands; a warning means it can, but someone
//! should look. The command line exits 3 when there is either, so a script can stop on it.

use crate::book::Book;
use crate::error::Result;
use crate::plan::{self, Run};

/// How much a finding matters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Warning,
    Fault,
}

impl Severity {
    /// The word for a report.
    pub fn word(self) -> &'static str {
        match self {
            Severity::Warning => "warning",
            Severity::Fault => "fault",
        }
    }
}

/// One thing the check found.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub severity: Severity,
    /// The order it is about, if it is about one.
    pub order: Option<String>,
    /// A short name for the rule, as `walk` or `yarns`.
    pub rule: &'static str,
    pub message: String,
}

impl Finding {
    fn new(
        severity: Severity,
        order: Option<&str>,
        rule: &'static str,
        message: String,
    ) -> Finding {
        Finding {
            severity,
            order: order.map(str::to_string),
            rule,
            message,
        }
    }
}

/// Fewest yarns a strand forms round with.
pub const FEWEST_YARNS: usize = 7;
/// Most yarns a register plate is drilled for.
pub const MOST_YARNS: usize = 400;
/// How far a rope may come out from its ordered size before it is worth a word.
pub const SIZE_TOLERANCE: f64 = 0.03;

/// Rules that look at each run of the plan: one finding an order, however many of its ropes
/// are too long.
fn walk_rules(book: &Book, runs: &[Run], found: &mut Vec<Finding>) {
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
fn design_rules(book: &Book, found: &mut Vec<Finding>) -> Result<()> {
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

/// Check a book, faults first.
pub fn check(book: &Book) -> Result<Vec<Finding>> {
    let runs = plan::runs(book)?;
    let mut found = Vec::new();
    walk_rules(book, &runs, &mut found);
    design_rules(book, &mut found)?;
    found.sort_by(|a, b| b.severity.cmp(&a.severity));
    Ok(found)
}
