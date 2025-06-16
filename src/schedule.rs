//! The work schedule: when each run is spun, laid and finished, and which orders will be late.
//!
//! Two things work at once: the spinning frames, which turn fibre into yarn, and the walk,
//! where the crew draws the yarn out, forms and lays the rope and finishes it. A run cannot go
//! on the walk until its yarn is spun, and the walk lays one run at a time. Runs go in the
//! order their earliest due dates fall. Hours of work become dates by the ropery's working
//! day, Monday to Friday.

use crate::book::{Book, Ropery};
use crate::date::Date;
use crate::error::{Error, Result};
use crate::hooks;
use crate::plan::Run;
use crate::splice;

/// Yarns the crew draws down the walk in one haul from the creel.
pub const YARNS_A_HAUL: usize = 24;
/// The pace the crew walks a haul down the walk, m a minute.
pub const HAUL_PACE: f64 = 50.0;
/// Minutes to whip a cut end.
pub const WHIP_MINUTES: f64 = 6.0;

/// Minutes to make one splice in a fibre: a smooth synthetic takes longer to tuck.
pub fn splice_minutes(kind: splice::Kind, fibre: &crate::fibre::Fibre) -> f64 {
    let base = match kind {
        splice::Kind::Eye | splice::Kind::Back => 15.0,
        splice::Kind::Short => 25.0,
        splice::Kind::Long => 45.0,
    };
    base * splice::tucks(fibre) as f64 / 3.0
}

/// The hours one run takes.
#[derive(Debug, Clone, PartialEq)]
pub struct Work {
    /// On the spinning frames, and in the tar kettle.
    pub spinning: f64,
    /// Drawing the yarns out down the walk.
    pub drawing: f64,
    /// At the hooks, forming and laying.
    pub laying: f64,
    /// Cutting, whipping and splicing.
    pub finishing: f64,
    /// Rigging the walk and the hooks before the yarns go down.
    pub setup: f64,
}

impl Work {
    /// Hours on the walk.
    pub fn walk(&self) -> f64 {
        self.setup + self.drawing + self.laying + self.finishing
    }
}

/// The hours a run takes at a ropery.
pub fn work(book: &Book, run: &Run) -> Result<Work> {
    let r = &book.ropery;
    let d = &run.design;
    let g = &d.geometry;
    let hawsers = if g.cable.is_some() { 3 } else { 1 };
    let yarns = d.rope.construction.kind.strands() * hawsers * d.rope.yarns;
    let yarn_kg = yarns as f64 * run.drawn * d.rope.yarn_tex * 1e-6;
    let mut spinning = yarn_kg / (r.spin_per_hour * r.spinners as f64);
    let mut finishing = 0.0;
    for p in &run.pieces {
        let order = book.order(&p.order)?;
        if order.tar.is_some() {
            // the kettle draws six ends at twenty metres a minute
            spinning += yarns as f64 * run.drawn / (20.0 * 6.0) / 60.0 / run.pieces.len() as f64;
        }
        finishing += 2.0 * WHIP_MINUTES / 60.0;
        for &k in &order.ends {
            finishing += splice_minutes(k, order.spec.fibre) / 60.0;
        }
    }
    let hauls = yarns.div_ceil(YARNS_A_HAUL) as f64;
    let drawing = hauls * 2.0 * run.drawn / HAUL_PACE / 60.0;
    let t = hooks::turns(g, run.drawn, r.method)?;
    let mut minutes = t.minutes(r.forming, r.laying)?;
    if g.cable.is_some() {
        let (turns, _) = hooks::cable_turns(g, t.rope)?;
        minutes = 3.0 * minutes + turns / r.laying;
    }
    Ok(Work {
        spinning,
        drawing,
        laying: minutes / 60.0,
        finishing,
        setup: r.setup,
    })
}

/// One run placed in the calendar.
#[derive(Debug, Clone, PartialEq)]
pub struct Slot {
    /// Index of the run in the plan.
    pub run: usize,
    pub work: Work,
    /// Hours from the start when the walk takes the run and when it is done.
    pub start: f64,
    pub end: f64,
    pub start_date: Date,
    pub end_date: Date,
    /// The earliest due date of its orders.
    pub due: Option<Date>,
}

impl Slot {
    /// Working days late, or none when it is on time or has no due date.
    pub fn late(&self) -> Option<i64> {
        let due = self.due?;
        let days = due.days_until(&self.end_date);
        (days > 0).then_some(days)
    }
}

/// The date an hour of work from the start falls on, counting only working days.
pub fn date_at(ropery: &Ropery, start: Date, hours: f64) -> Date {
    if !ropery.closed.is_empty() {
        return date_at_closed(ropery, start, hours);
    }
    let whole = (hours / ropery.hours - 1e-9).floor().clamp(0.0, 1e7) as i64;
    // whole weeks first, five working days to seven of the calendar, then day by day
    let mut d = start.working_day().add_days(whole / 5 * 7);
    for _ in 0..whole % 5 {
        d = d.add_days(1).working_day();
    }
    d
}

/// A working day on or after a date that is neither a weekend nor a closed day.
fn open_day(ropery: &Ropery, d: Date) -> Date {
    let mut d = d.working_day();
    while ropery.closed.contains(&d) {
        d = d.add_days(1).working_day();
    }
    d
}

/// The date an hour of work falls on with closed days to skip, day by day.
fn date_at_closed(ropery: &Ropery, start: Date, hours: f64) -> Date {
    let whole = (hours / ropery.hours - 1e-9).floor().clamp(0.0, 1e6) as i64;
    let mut d = open_day(ropery, start);
    for _ in 0..whole {
        d = open_day(ropery, d.add_days(1));
    }
    d
}

/// Schedule every run, the earliest due first, from the ropery's start or a given date.
pub fn schedule(book: &Book, runs: &[Run], from: Option<Date>) -> Result<Vec<Slot>> {
    let start = from
        .or(book.ropery.start)
        .ok_or_else(|| Error::spec("give the schedule a start date, or set one in the book"))?;
    let due_of = |run: &Run| -> Option<Date> {
        run.pieces
            .iter()
            .filter_map(|p| book.order(&p.order).ok().and_then(|o| o.due))
            .min()
    };
    let mut order: Vec<usize> = (0..runs.len()).collect();
    order.sort_by_key(|&i| (due_of(&runs[i]).map_or(i64::MAX, |d| d.number()), i));
    let (mut spun_until, mut walk_free) = (0.0f64, 0.0f64);
    let mut out = Vec::new();
    for i in order {
        let w = work(book, &runs[i])?;
        spun_until += w.spinning;
        let begin = walk_free.max(spun_until);
        let end = begin + w.walk();
        walk_free = end;
        out.push(Slot {
            run: i,
            start_date: date_at(&book.ropery, start, begin),
            end_date: date_at(&book.ropery, start, end),
            start: begin,
            end,
            due: due_of(&runs[i]),
            work: w,
        });
    }
    Ok(out)
}
