//! Rules about the fibre in the store and the days in the calendar.

use super::{Finding, Severity};
use crate::book::Book;
use crate::error::Result;
use crate::plan::{self, Run};

/// Rules about the fibre in the store, when the book keeps a stock list.
pub(super) fn stock_rules(book: &Book, runs: &[Run], found: &mut Vec<Finding>) {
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
pub(super) fn due_rules(book: &Book, runs: &[Run], found: &mut Vec<Finding>) -> Result<()> {
    for o in &book.orders {
        let Some(due) = o.due else { continue };
        if book.ropery.closed.contains(&due) || due.is_weekend() {
            found.push(Finding::new(
                Severity::Warning,
                Some(&o.id),
                "due",
                format!("it is due on {due}, a day the ropery is shut; agree the day before"),
            ));
        }
        if let Some(start) = book.ropery.start {
            if due < start {
                found.push(Finding::new(
                    Severity::Fault,
                    Some(&o.id),
                    "due",
                    format!("it is due on {due}, before the walk starts on {start}"),
                ));
            }
        }
    }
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
