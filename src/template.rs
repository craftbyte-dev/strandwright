//! A starting order book for a new ropery, every field written out with a note, for `new`.

use crate::error::{positive, Result};
use crate::units::{self, System};

/// What the template is filled in with.
#[derive(Debug, Clone, PartialEq)]
pub struct Starter {
    pub name: String,
    /// The walk, m.
    pub walk: f64,
    pub system: System,
    pub fibre: String,
    pub currency: String,
}

/// The template text for a ropery: it reads back as an order book with one stock line and
/// one order, ready to copy.
pub fn order_book(s: &Starter) -> Result<String> {
    positive("a walk length", s.walk)?;
    crate::fibre::named(&s.fibre)?;
    let (walk, size, length, eye) = match s.system {
        System::Metric => (
            format!("{} m", units::fixed(s.walk, 0)),
            "24 mm".to_string(),
            "100 m".to_string(),
            "300 mm".to_string(),
        ),
        System::Imperial => (
            format!("{} ft", units::fixed(s.walk / units::FOOT, 0)),
            "3 in circ".to_string(),
            "50 fathom".to_string(),
            "12 in".to_string(),
        ),
    };
    let units_name = match s.system {
        System::Metric => "metric",
        System::Imperial => "imperial",
    };
    let fibre = crate::fibre::named(&s.fibre)?.name;
    let held = match s.system {
        System::Metric => "500 kg",
        System::Imperial => "1100 lb",
    };
    Ok(format!(
        r#"# Order book for {name}. Every quantity carries its unit; any unit the command line
# takes will do. Run `strandwright check` on this file before setting up the walk.

[ropery]
name = "{name}"
walk = "{walk}"             # head of the walk to the sledge at its furthest
end_waste = "1 fathom"      # yarn lost at each end round the hooks
units = "{units_name}"          # metric or imperial, for the reports
forming = "60 rpm"          # forming hook speed
laying = "40 rpm"           # laying hook speed
method = "after-turn"       # or harden-first
spinners = 1                # spinning frames
spin_per_hour = "20 kg"     # yarn each frame spins in an hour
hours = 8.0                 # working hours a day
crew = 3                    # hands on the walk
wage = 18.0                 # an hour of one hand's time
currency = "{currency}"
overhead = 0.3              # on labour
margin = 0.2                # on cost
tar_price = 3.5             # a kilogram of tar
start = "2025-06-02"        # the first day of the schedule
setup = "30 min"            # rigging the walk and the hooks for each run
closed = ["2025-08-25"]     # days the ropery is shut, skipped by the schedule

[[stock]]
fibre = "{fibre}"
held = "{held}"
price = 4.0                 # a kilogram

[[order]]
id = "001"
customer = "First Customer"
fibre = "{fibre}"
size = "{size}"             # across, or girth as "3 in circ"
length = "{length}"         # each rope, finished
count = 1
kind = "hawser"             # hawser, shroud or cable
hardness = "medium"         # soft, medium or hard
ends = ["eye", "back"]      # eye, short, long or back splices
eye = "{eye}"
due = "2025-06-20"
load = "2 kN"               # what the customer will put on it at work
use = "static"              # mooring, static, towing, lifting, shock or people
"#,
        name = s.name,
        currency = s.currency,
    ))
}
