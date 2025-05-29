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

/// The working load an order's rope will carry: the lower of its built up and guide strengths,
/// cut by its tarring and its weakest spliced end, over the use's factor.
pub fn working_load(order: &crate::book::Order) -> Result<f64> {
    let d = order.design()?;
    let built = crate::strength::breaking_force(&d.rope)?.force;
    let guide =
        crate::strength::guide(d.rope.fibre, d.rope.construction.kind, d.geometry.diameter)?;
    let mut breaking = built.min(guide);
    if let Some(level) = order.tar {
        breaking *= level.strength_kept();
    }
    let weakest = order
        .ends
        .iter()
        .filter_map(|k| crate::knots::named(k.name()).ok())
        .map(|t| t.efficiency)
        .fold(1.0, f64::min);
    breaking *= weakest;
    let use_ = match order.use_ {
        Some(u) => u,
        None => crate::knots::use_named("static")?,
    };
    Ok(breaking / use_.factor)
}

/// Rules about what each rope must hold and how it behaves under it.
fn strength_rules(book: &Book, found: &mut Vec<Finding>) -> Result<()> {
    for o in &book.orders {
        let id = Some(o.id.as_str());
        if let Some(load) = o.load {
            let can = working_load(o)?;
            if can < load {
                found.push(Finding::new(
                    Severity::Fault,
                    id,
                    "strength",
                    format!(
                        "it carries {:.2} kN at work and the customer means to put {:.2} kN on it; go up a size",
                        can / 1e3,
                        load / 1e3
                    ),
                ));
            }
        }
        if let Some(u) = o.use_ {
            if matches!(u.name, "lifting" | "people") {
                let d = o.design()?;
                let torque = crate::form::torque_factor(&d.rope)?;
                if torque.abs() >= 0.08 {
                    found.push(Finding::new(
                        Severity::Warning,
                        id,
                        "torque",
                        format!(
                            "a laid rope unlays under a hanging load (torque {torque:.3}); fit a swivel or use a plaited rope"
                        ),
                    ));
                }
            }
        }
    }
    Ok(())
}

/// Rules about the water and weather a rope will work in.
fn weather_rules(book: &Book, found: &mut Vec<Finding>) {
    use crate::fibre::{Grade, Origin};
    use crate::strength::Exposure;
    for o in &book.orders {
        let f = o.spec.fibre;
        let id = Some(o.id.as_str());
        if o.floats && !f.floats {
            found.push(Finding::new(
                Severity::Fault,
                id,
                "floats",
                format!("{} sinks; a rope that must float wants polypropylene, polyethylene, hmpe or coir", f.name),
            ));
        }
        if o.exposure != Some(Exposure::Outdoors) {
            continue;
        }
        if f.sunlight == Grade::Poor {
            found.push(Finding::new(
                Severity::Warning,
                id,
                "sunlight",
                format!("{} perishes in sunlight; ask for a stabilised or covered rope, and inspect it often", f.name),
            ));
        }
        if f.origin == Origin::Natural && f.rot == Grade::Poor && o.tar.is_none() {
            found.push(Finding::new(
                Severity::Warning,
                id,
                "rot",
                format!("untarred {} rots in the weather; tar the yarn", f.name),
            ));
        }
    }
}

/// Rules about the fibre in the store, when the book keeps a stock list.
fn stock_rules(book: &Book, runs: &[Run], found: &mut Vec<Finding>) {
    if book.stock.is_empty() {
        return;
    }
    for need in plan::needs(book, runs) {
        let users: Vec<&str> = book
            .orders
            .iter()
            .filter(|o| o.spec.fibre.name == need.fibre.name)
            .map(|o| o.id.as_str())
            .collect();
        match book.stock_of(need.fibre) {
            None => found.push(Finding::new(
                Severity::Fault,
                None,
                "stock",
                format!(
                    "no {} in the store for {}; buy {:.0} kg",
                    need.fibre.name,
                    users.join(", "),
                    need.fibre_mass
                ),
            )),
            Some(_) if need.short() > 0.0 => found.push(Finding::new(
                Severity::Warning,
                None,
                "stock",
                format!(
                    "{} needs {:.0} kg of {} and the store holds {:.0} kg; buy {:.0} kg",
                    users.join(", "),
                    need.fibre_mass,
                    need.fibre.name,
                    need.held,
                    need.short()
                ),
            )),
            Some(_) => {}
        }
    }
}

/// Rules about the calendar, when the book has a start date.
fn due_rules(book: &Book, runs: &[Run], found: &mut Vec<Finding>) -> Result<()> {
    if book.ropery.start.is_none() {
        return Ok(());
    }
    let mut late: Vec<(String, i64)> = Vec::new();
    for slot in crate::schedule::schedule(book, runs, None)? {
        let Some(days) = slot.late() else { continue };
        for id in runs[slot.run].orders() {
            match late.iter_mut().find(|l| l.0 == id) {
                Some(l) => l.1 = l.1.max(days),
                None => late.push((id.to_string(), days)),
            }
        }
    }
    for (id, days) in late {
        found.push(Finding::new(
            Severity::Warning,
            Some(&id),
            "due",
            format!("it will be done {days} days after its due date"),
        ));
    }
    Ok(())
}

/// Check a book, faults first.
pub fn check(book: &Book) -> Result<Vec<Finding>> {
    let runs = plan::runs(book)?;
    let mut found = Vec::new();
    walk_rules(book, &runs, &mut found);
    design_rules(book, &mut found)?;
    strength_rules(book, &mut found)?;
    stock_rules(book, &runs, &mut found);
    weather_rules(book, &mut found);
    due_rules(book, &runs, &mut found)?;
    found.sort_by(|a, b| b.severity.cmp(&a.severity));
    Ok(found)
}
