//! Checking an order book before the walk is set up: anything that cannot be made as ordered,
//! and anything a ropemaker would want to look at first.
//!
//! A fault means the order cannot be made as it stands; a warning means it can, but someone
//! should look. The command line exits 3 when there is either, so a script can stop on it.

use crate::book::Book;
use crate::error::Result;
use crate::plan;

mod holding;
mod making;
mod store;

pub use holding::working_load;
pub use making::{FEWEST_YARNS, MOST_YARNS, SIZE_TOLERANCE};

/// Every rule the check knows, by the name its findings carry, with what it looks for.
pub const RULES: [(&str, &str); 11] = [
    ("walk", "a rope that needs more walk than the ropery has"),
    (
        "yarns",
        "too few yarns to form a round strand, or too many for a plate",
    ),
    ("size", "a rope that comes out far from its ordered size"),
    (
        "strength",
        "a rope too weak for the load the customer means to put on it",
    ),
    ("use", "a load given without saying what the rope is for"),
    ("torque", "a laid rope hanging a load, which will spin"),
    ("floats", "a rope that must float in a fibre that sinks"),
    (
        "sunlight",
        "a fibre that perishes in sunlight, ordered for outdoors",
    ),
    (
        "rot",
        "an untarred natural fibre that rots, ordered for outdoors",
    ),
    (
        "stock",
        "fibre the store does not hold, or not enough of it",
    ),
    ("due", "a due date the ropery cannot keep"),
];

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

/// Check a book, faults first.
pub fn check(book: &Book) -> Result<Vec<Finding>> {
    let runs = plan::runs(book)?;
    let mut found = Vec::new();
    making::walk_rules(book, &runs, &mut found);
    making::design_rules(book, &mut found)?;
    holding::strength_rules(book, &mut found)?;
    store::stock_rules(book, &runs, &mut found);
    holding::weather_rules(book, &mut found);
    store::due_rules(book, &runs, &mut found)?;
    found.sort_by(|a, b| b.severity.cmp(&a.severity));
    Ok(found)
}
