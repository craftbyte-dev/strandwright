//! The rope log: ropes a ropery has made and keeps an eye on in service, their inspections,
//! and when each should be cut up.
//!
//! A rope loses strength with age and weather, with wear on its outside, and with every yarn
//! that breaks. The assessment starts from the rope's strength new, takes off what its years
//! cost by its fibre and exposure, what its wear costs (strength goes with the section, so
//! with the square of what is left of the diameter) and what its broken yarns cost, and
//! compares what is left with what it was made to carry. Rot in a natural rope and glazing
//! from heat in a synthetic one condemn it whatever the sums say.

use serde::Deserialize;

use crate::construction::Kind;
use crate::date::Date;
use crate::design::{self, Spec};
use crate::error::{Error, Result};
use crate::fibre;
use crate::knots::{self, Use};
use crate::strength::{self, Condition, Exposure};
use crate::tar::Level;
use crate::units::{self, Dimension};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLog {
    #[serde(default)]
    rope: Vec<RawRope>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRope {
    id: String,
    fibre: String,
    size: String,
    kind: Option<String>,
    hardness: Option<String>,
    made: String,
    #[serde(rename = "use")]
    use_: Option<String>,
    exposure: Option<String>,
    tarred: Option<String>,
    load: Option<String>,
    place: Option<String>,
    #[serde(default)]
    inspection: Vec<RawInspection>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawInspection {
    date: String,
    wear: Option<String>,
    broken: Option<usize>,
    rot: Option<bool>,
    glazed: Option<bool>,
    note: Option<String>,
}

/// One look at a rope.
#[derive(Debug, Clone, PartialEq)]
pub struct Inspection {
    pub date: Date,
    /// Share of the diameter worn away.
    pub wear: f64,
    /// Yarns broken in the worst lay.
    pub broken: usize,
    pub rot: bool,
    pub glazed: bool,
    pub note: String,
}

/// A rope in service.
#[derive(Debug, Clone, PartialEq)]
pub struct InService {
    pub id: String,
    pub spec: Spec,
    pub made: Date,
    pub use_: &'static Use,
    pub exposure: Exposure,
    pub tar: Option<Level>,
    /// The load it carries at work, N.
    pub load: Option<f64>,
    /// Where it works.
    pub place: String,
    pub inspections: Vec<Inspection>,
}

fn fraction_text(text: &str) -> Result<f64> {
    let t = text.trim();
    let v = match t.strip_suffix('%') {
        Some(p) => p.trim().parse::<f64>().map(|v| v / 100.0),
        None => t.parse::<f64>(),
    }
    .map_err(|_| Error::Parse {
        what: "a share (12% or 0.12)",
        text: text.to_string(),
    })?;
    crate::error::fraction("a share", v)
}

fn rope(r: RawRope) -> Result<InService> {
    let id = r.id.clone();
    let tag = |e: Error| Error::spec(format!("rope {id}: {e}"));
    let kind = r
        .kind
        .as_deref()
        .map(Kind::parse)
        .transpose()
        .map_err(tag)?
        .unwrap_or(Kind::Hawser);
    let mut spec = Spec::new(
        kind,
        fibre::named(&r.fibre).map_err(tag)?,
        units::size(&r.size).map_err(tag)?,
    )
    .map_err(tag)?;
    if let Some(h) = &r.hardness {
        spec.hardness = design::Hardness::parse(h).map_err(tag)?;
    }
    let tar = r
        .tarred
        .as_deref()
        .map(Level::parse)
        .transpose()
        .map_err(tag)?;
    if tar.is_some() {
        crate::tar::check_fibre(spec.fibre).map_err(tag)?;
    }
    let made = Date::parse(&r.made).map_err(tag)?;
    let mut inspections = Vec::new();
    for i in r.inspection {
        let date = Date::parse(&i.date).map_err(tag)?;
        if date < made {
            return Err(tag(Error::spec(format!(
                "inspected on {date}, before it was made"
            ))));
        }
        inspections.push(Inspection {
            date,
            wear: i
                .wear
                .as_deref()
                .map(fraction_text)
                .transpose()
                .map_err(tag)?
                .unwrap_or(0.0),
            broken: i.broken.unwrap_or(0),
            rot: i.rot.unwrap_or(false),
            glazed: i.glazed.unwrap_or(false),
            note: i.note.unwrap_or_default(),
        });
    }
    inspections.sort_by_key(|i| i.date);
    Ok(InService {
        use_: knots::use_named(r.use_.as_deref().unwrap_or("static")).map_err(tag)?,
        exposure: Exposure::parse(r.exposure.as_deref().unwrap_or("sheltered")).map_err(tag)?,
        load: r
            .load
            .as_deref()
            .map(|l| units::read_positive(Dimension::Force, l))
            .transpose()
            .map_err(tag)?,
        place: r.place.unwrap_or_default(),
        id: r.id,
        spec,
        made,
        tar,
        inspections,
    })
}

/// Read a rope log from TOML text.
pub fn parse(text: &str) -> Result<Vec<InService>> {
    let raw: RawLog =
        toml::from_str(text).map_err(|e| Error::spec(format!("not a rope log: {e}")))?;
    let mut out: Vec<InService> = Vec::new();
    for r in raw.rope {
        let r = rope(r)?;
        if out.iter().any(|x| x.id == r.id) {
            return Err(Error::spec(format!("rope {} is in the log twice", r.id)));
        }
        out.push(r);
    }
    Ok(out)
}

/// Read a rope log from a file.
pub fn read(path: &std::path::Path) -> Result<Vec<InService>> {
    let text = std::fs::read_to_string(path).map_err(|e| Error::io(path, e))?;
    parse(&text).map_err(|e| Error::io(path, e))
}

/// What to do with a rope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verdict {
    Fit,
    Watch,
    Discard,
}

impl Verdict {
    /// The word for a report.
    pub fn word(self) -> &'static str {
        match self {
            Verdict::Fit => "fit",
            Verdict::Watch => "watch",
            Verdict::Discard => "discard",
        }
    }
}

/// Wear beyond which a rope is cut up whatever else.
pub const WEAR_LIMIT: f64 = 0.10;
/// Share of new strength below which a rope is cut up.
pub const DISCARD_SHARE: f64 = 0.6;
/// Share of new strength below which a rope is watched.
pub const WATCH_SHARE: f64 = 0.75;

/// A rope's state on a day.
#[derive(Debug, Clone, PartialEq)]
pub struct Assessment {
    pub on: Date,
    /// Years in service.
    pub years: f64,
    /// Strength new, N.
    pub new: f64,
    /// Strength now, N.
    pub now: f64,
    pub verdict: Verdict,
    /// Why, in a few words each.
    pub reasons: Vec<String>,
}

impl Assessment {
    /// Strength now as a share of new.
    pub fn share(&self) -> f64 {
        self.now / self.new
    }
}

impl InService {
    /// Assess the rope on a day, from its latest inspection on or before it.
    pub fn assess(&self, on: Date) -> Result<Assessment> {
        let d = design::design(&self.spec)?;
        let built = strength::breaking_force(&d.rope)?.force;
        let new = built.min(strength::guide(
            self.spec.fibre,
            self.spec.construction.kind,
            d.geometry.diameter,
        )?);
        let years = (self.made.days_until(&on) as f64 / 365.25).max(0.0);
        let c = Condition {
            wet: false,
            tarred: self.tar.is_some(),
            years,
            exposure: self.exposure,
        };
        let (aged, _) = strength::condition_factor(self.spec.fibre, &c)?;
        let last = self.inspections.iter().rev().find(|i| i.date <= on);
        let mut reasons = Vec::new();
        let mut verdict = Verdict::Fit;
        let mut share = aged;
        if let Some(i) = last {
            share *= (1.0 - i.wear).powi(2);
            let yarns = d.rope.yarns * d.rope.construction.kind.strands();
            share *= (1.0 - i.broken as f64 / yarns as f64).max(0.0);
            if i.rot {
                verdict = Verdict::Discard;
                reasons.push("rot in the yarns".to_string());
            }
            if i.glazed {
                verdict = Verdict::Discard;
                reasons.push("glazed by heat".to_string());
            }
            if i.wear > WEAR_LIMIT {
                verdict = Verdict::Discard;
                reasons.push(format!("worn {:.0}% of its diameter", i.wear * 100.0));
            } else if i.wear > WEAR_LIMIT / 2.0 {
                verdict = verdict.max(Verdict::Watch);
                reasons.push(format!("worn {:.0}%", i.wear * 100.0));
            }
        } else {
            verdict = Verdict::Watch;
            reasons.push("never inspected".to_string());
        }
        let now = new * share;
        if share < DISCARD_SHARE {
            verdict = Verdict::Discard;
            reasons.push(format!("down to {:.0}% of its strength", share * 100.0));
        } else if share < WATCH_SHARE {
            verdict = verdict.max(Verdict::Watch);
            reasons.push(format!("down to {:.0}% of its strength", share * 100.0));
        }
        if let Some(load) = self.load {
            if now / load < self.use_.factor {
                verdict = Verdict::Discard;
                reasons.push(format!(
                    "carries its load at a factor of {:.1}, under the {:.0} for {}",
                    now / load,
                    self.use_.factor,
                    self.use_.name
                ));
            }
        }
        Ok(Assessment {
            on,
            years,
            new,
            now,
            verdict,
            reasons,
        })
    }

    /// The date of the latest inspection, if there has been one.
    pub fn last_inspected(&self) -> Option<Date> {
        self.inspections.last().map(|i| i.date)
    }
}

/// Months between inspections for a use and an exposure: ropes people hang from every three
/// months, lifting, shock and towing ropes every six, the rest every year, or six months when
/// they live outdoors.
pub fn interval_months(use_: &Use, exposure: Exposure) -> u32 {
    match use_.name {
        "people" => 3,
        "lifting" | "shock" | "towing" => 6,
        _ if exposure == Exposure::Outdoors => 6,
        _ => 12,
    }
}

impl InService {
    /// When the rope should next be inspected: its interval after the last inspection, or
    /// after it was made, halved while it is being watched. A rope to cut up is due now.
    pub fn next_inspection(&self, a: &Assessment) -> Date {
        let last = self.last_inspected().unwrap_or(self.made);
        let mut months = interval_months(self.use_, self.exposure);
        match a.verdict {
            Verdict::Discard => return last.min(a.on),
            Verdict::Watch => months /= 2,
            Verdict::Fit => {}
        }
        last.add_days((f64::from(months) * 30.44).round() as i64)
    }
}

/// Put a new inspection into a log's text under the rope it belongs to, keeping everything
/// else as it was. TOML attaches a `[[rope.inspection]]` table to the rope above it, so the
/// table goes just before the next rope's header. The result is read back to be sure.
pub fn add_inspection(text: &str, id: &str, i: &Inspection) -> Result<String> {
    let before = parse(text)?;
    let count = before
        .iter()
        .find(|r| r.id == id)
        .ok_or_else(|| Error::spec(format!("no rope {id} in the log")))?
        .inspections
        .len();
    let lines: Vec<&str> = text.lines().collect();
    let id_line = format!("id = \"{id}\"");
    let mut start = None;
    let mut header = None;
    for (n, l) in lines.iter().enumerate() {
        if l.trim() == "[[rope]]" {
            header = Some(n);
        }
        if l.trim() == id_line && header.is_some() {
            start = header;
            break;
        }
    }
    let start =
        start.ok_or_else(|| Error::spec(format!("rope {id} is not written as id = \"{id}\"")))?;
    let end = lines
        .iter()
        .enumerate()
        .skip(start + 1)
        .find(|(_, l)| l.trim() == "[[rope]]")
        .map_or(lines.len(), |(n, _)| n);
    let mut block = vec![
        String::new(),
        "[[rope.inspection]]".to_string(),
        format!("date = \"{}\"", i.date),
    ];
    if i.wear > 0.0 {
        block.push(format!(
            "wear = \"{}%\"",
            crate::units::fixed(i.wear * 100.0, 1)
        ));
    }
    if i.broken > 0 {
        block.push(format!("broken = {}", i.broken));
    }
    if i.rot {
        block.push("rot = true".to_string());
    }
    if i.glazed {
        block.push("glazed = true".to_string());
    }
    if !i.note.is_empty() {
        block.push(format!(
            "note = \"{}\"",
            i.note.replace('\\', "\\\\").replace('"', "\\\"")
        ));
    }
    // keep a blank line between the new table and the next rope
    let mut tail_at = end;
    while tail_at > start && lines[tail_at - 1].trim().is_empty() {
        tail_at -= 1;
    }
    let mut out: Vec<String> = lines[..tail_at].iter().map(|l| l.to_string()).collect();
    out.extend(block);
    if end < lines.len() {
        out.push(String::new());
    }
    out.extend(lines[end..].iter().map(|l| l.to_string()));
    let mut text = out.join("\n");
    text.push('\n');
    let after = parse(&text)?;
    let now = after
        .iter()
        .find(|r| r.id == id)
        .map_or(0, |r| r.inspections.len());
    if now != count + 1 {
        return Err(Error::spec("the inspection did not land under its rope"));
    }
    Ok(text)
}
