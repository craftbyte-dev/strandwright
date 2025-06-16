//! The order book: a ropery, the fibre it holds and the ropes it has been asked to make, read
//! from a TOML file.
//!
//! ```toml
//! [ropery]
//! name = "Brackenholme Ropery"
//! walk = "300 m"
//!
//! [[stock]]
//! fibre = "manila"
//! held = "800 kg"
//! price = 4.20
//!
//! [[order]]
//! id = "A101"
//! customer = "Harbour Trust"
//! fibre = "manila"
//! size = "24 mm"
//! length = "220 m"
//! ```
//!
//! Every quantity is written with its unit, as the command line takes them; unknown fields
//! are refused, so a misspelt one is never silently ignored.

use serde::Deserialize;

use crate::construction::{Construction, Kind};
use crate::date::Date;
use crate::design::{Hardness, Spec};
use crate::error::{fraction, positive, Error, Result};
use crate::fibre::{self, Fibre};
use crate::hooks::Method;
use crate::knots::{self, Use};
use crate::splice;
use crate::tar::Level;
use crate::units::{self, Dimension, System};
use crate::walk::Walk;
use crate::yarn::Hand;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawBook {
    ropery: RawRopery,
    #[serde(default)]
    fibre: Vec<RawFibre>,
    #[serde(default)]
    stock: Vec<RawStock>,
    #[serde(default)]
    order: Vec<RawOrder>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRopery {
    name: String,
    walk: String,
    end_waste: Option<String>,
    units: Option<String>,
    forming: Option<String>,
    laying: Option<String>,
    method: Option<String>,
    spinners: Option<usize>,
    spin_per_hour: Option<String>,
    hours: Option<f64>,
    crew: Option<usize>,
    wage: Option<f64>,
    currency: Option<String>,
    overhead: Option<f64>,
    margin: Option<f64>,
    tar_price: Option<f64>,
    start: Option<String>,
    setup: Option<String>,
    #[serde(default)]
    closed: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFibre {
    name: String,
    like: String,
    tenacity: Option<String>,
    elongation: Option<String>,
    guide: Option<f64>,
    note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawStock {
    fibre: String,
    held: String,
    price: f64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawOrder {
    id: String,
    customer: String,
    fibre: String,
    size: String,
    length: String,
    kind: Option<String>,
    hardness: Option<String>,
    lay: Option<String>,
    yarn: Option<String>,
    count: Option<usize>,
    tarred: Option<String>,
    ends: Option<Vec<String>>,
    eye: Option<String>,
    due: Option<String>,
    load: Option<String>,
    #[serde(rename = "use")]
    use_: Option<String>,
    floats: Option<bool>,
    exposure: Option<String>,
    lay_angle: Option<String>,
    strand_angle: Option<String>,
}

/// The ropery: its walk, its machines and its people.
#[derive(Debug, Clone, PartialEq)]
pub struct Ropery {
    pub name: String,
    pub walk: Walk,
    pub system: System,
    /// Forming hook speed, turns a minute.
    pub forming: f64,
    /// Laying hook speed, turns a minute.
    pub laying: f64,
    pub method: Method,
    /// Spinning frames.
    pub spinners: usize,
    /// Yarn each frame spins in an hour, kg.
    pub spin_per_hour: f64,
    /// Working hours in a day.
    pub hours: f64,
    /// People on the walk.
    pub crew: usize,
    /// An hour of one person's time, in the currency.
    pub wage: f64,
    pub currency: String,
    /// Overhead as a share of labour.
    pub overhead: f64,
    /// Margin as a share of cost.
    pub margin: f64,
    /// Price of a kilogram of tar.
    pub tar_price: f64,
    /// Hours to rig the walk and the hooks for each run.
    pub setup: f64,
    /// Days the ropery is shut, which the schedule skips.
    pub closed: Vec<Date>,
    /// The first working day of the schedule.
    pub start: Option<Date>,
}

/// Fibre held in the store.
#[derive(Debug, Clone, PartialEq)]
pub struct Stock {
    pub fibre: &'static Fibre,
    /// Held, kg.
    pub held: f64,
    /// Price a kilogram.
    pub price: f64,
}

/// One order.
#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    pub id: String,
    pub customer: String,
    pub spec: Spec,
    /// Each rope's finished length, m.
    pub length: f64,
    /// Ropes of this length.
    pub count: usize,
    pub tar: Option<Level>,
    pub ends: Vec<splice::Kind>,
    /// An eye's inside length, m.
    pub eye: Option<f64>,
    pub due: Option<Date>,
    /// The working load the customer means to put on it, N.
    pub load: Option<f64>,
    pub use_: Option<&'static Use>,
    /// The customer needs a rope that floats.
    pub floats: bool,
    /// Where the rope will work, if the customer said.
    pub exposure: Option<crate::strength::Exposure>,
}

/// The whole book.
#[derive(Debug, Clone, PartialEq)]
pub struct Book {
    pub ropery: Ropery,
    /// The ropery's own fibres, from its own yarn tests.
    pub fibres: Vec<&'static Fibre>,
    pub stock: Vec<Stock>,
    pub orders: Vec<Order>,
}

fn quantity(what: &str, d: Dimension, text: &str) -> Result<f64> {
    units::read_positive(d, text).map_err(|e| Error::spec(format!("{what}: {e}")))
}

fn ropery(r: RawRopery) -> Result<Ropery> {
    let walk_length = quantity("the walk", Dimension::Length, &r.walk)?;
    let waste = match &r.end_waste {
        Some(t) => units::read(Dimension::Length, t)?,
        None => units::FATHOM,
    };
    let rpm = |t: &Option<String>, default: f64, what: &str| match t {
        Some(t) => quantity(what, Dimension::Rotation, t),
        None => Ok(default),
    };
    let hours = r.hours.unwrap_or(8.0);
    if !(hours > 0.0 && hours <= 24.0) {
        return Err(Error::spec(format!("a working day of {hours} hours")));
    }
    let wage = r.wage.unwrap_or(0.0);
    if !(wage.is_finite() && wage >= 0.0) {
        return Err(Error::spec(format!("a wage of {wage}")));
    }
    Ok(Ropery {
        name: r.name,
        walk: Walk::with_waste(walk_length, waste)?,
        system: match &r.units {
            Some(u) => System::parse(u)?,
            None => System::Metric,
        },
        forming: rpm(&r.forming, 60.0, "the forming hooks")?,
        laying: rpm(&r.laying, 40.0, "the laying hook")?,
        method: match &r.method {
            Some(m) => Method::parse(m)?,
            None => Method::AfterTurn,
        },
        spinners: r.spinners.unwrap_or(1).max(1),
        spin_per_hour: match &r.spin_per_hour {
            Some(t) => quantity("the spinning rate", Dimension::Mass, t)?,
            None => 20.0,
        },
        hours,
        crew: r.crew.unwrap_or(3).max(1),
        wage,
        currency: r.currency.unwrap_or_else(|| "GBP".to_string()),
        overhead: fraction("the overhead", r.overhead.unwrap_or(0.3))?,
        margin: fraction("the margin", r.margin.unwrap_or(0.2))?,
        tar_price: match r.tar_price {
            Some(p) if p.is_finite() && p >= 0.0 => p,
            Some(p) => return Err(Error::spec(format!("tar priced at {p}"))),
            None => 3.5,
        },
        start: r.start.as_deref().map(Date::parse).transpose()?,
        setup: match &r.setup {
            Some(t) => units::read(Dimension::Time, t)? / 3600.0,
            None => 0.5,
        },
        closed: r
            .closed
            .iter()
            .map(|d| Date::parse(d))
            .collect::<Result<Vec<_>>>()?,
    })
}

/// A ropery's own fibre, from a catalogue fibre it is like and the figures it has tested. It
/// lives as long as the program, as the catalogue's do.
fn own_fibre(f: RawFibre) -> Result<&'static Fibre> {
    let name = f.name.trim().to_ascii_lowercase();
    let tag = |e: Error| Error::spec(format!("fibre {name}: {e}"));
    if fibre::named(&name).is_ok() {
        return Err(tag(Error::spec(
            "the catalogue already has a fibre of that name",
        )));
    }
    let mut own = fibre::named(&f.like).map_err(tag)?.clone();
    if let Some(t) = &f.tenacity {
        own.tenacity = units::tenacity(t).map_err(tag)?;
    }
    if let Some(e) = &f.elongation {
        let pct = e
            .trim()
            .strip_suffix('%')
            .ok_or_else(|| tag(Error::spec("give the stretch at break as a percentage")))?;
        let v: f64 = pct
            .trim()
            .parse()
            .map_err(|_| tag(Error::spec(format!("a stretch of {e}"))))?;
        own.elongation = positive("a stretch at break", v / 100.0).map_err(tag)?;
    }
    if let Some(g) = f.guide {
        own.guide = positive("a guide figure", g).map_err(tag)?;
    }
    own.name = Box::leak(name.clone().into_boxed_str());
    own.aliases = &[];
    if let Some(n) = f.note {
        own.note = Box::leak(n.into_boxed_str());
    }
    Ok(Box::leak(Box::new(own)))
}

/// A fibre by name: the ropery's own first, then the catalogue's.
fn find_fibre(name: &str, own: &[&'static Fibre]) -> Result<&'static Fibre> {
    let key = name.trim().to_ascii_lowercase();
    match own.iter().find(|f| f.name == key) {
        Some(f) => Ok(f),
        None => fibre::named(name),
    }
}

fn order(o: RawOrder, own: &[&'static Fibre]) -> Result<Order> {
    let id = o.id.trim().to_string();
    if id.is_empty() {
        return Err(Error::spec("an order has no id"));
    }
    let tag = |e: Error| Error::spec(format!("order {id}: {e}"));
    let kind = o
        .kind
        .as_deref()
        .map(Kind::parse)
        .transpose()
        .map_err(tag)?
        .unwrap_or(Kind::Hawser);
    let fib = find_fibre(&o.fibre, own).map_err(tag)?;
    let mut spec = Spec::new(kind, fib, units::size(&o.size).map_err(tag)?).map_err(tag)?;
    if let Some(h) = &o.hardness {
        spec.hardness = Hardness::parse(h).map_err(tag)?;
    }
    if let Some(l) = &o.lay {
        spec.construction = Construction {
            kind,
            lay: Hand::parse(l).map_err(tag)?,
        };
    }
    spec.lay_angle = o
        .lay_angle
        .as_deref()
        .map(units::degrees)
        .transpose()
        .map_err(tag)?;
    spec.strand_angle = o
        .strand_angle
        .as_deref()
        .map(units::degrees)
        .transpose()
        .map_err(tag)?;
    if let Some(y) = &o.yarn {
        spec.yarn_tex = Some(units::tex(y).map_err(tag)?);
    }
    let ends = o
        .ends
        .unwrap_or_default()
        .iter()
        .map(|e| splice::Kind::parse(e))
        .collect::<Result<Vec<_>>>()
        .map_err(tag)?;
    if ends.len() > 2 {
        return Err(tag(Error::spec("a rope has two ends at most")));
    }
    let eye = o
        .eye
        .as_deref()
        .map(|e| units::read_positive(Dimension::Length, e))
        .transpose()
        .map_err(tag)?;
    if ends.contains(&splice::Kind::Eye) && eye.is_none() {
        return Err(tag(Error::spec("an eye splice needs the eye's size")));
    }
    let count = o.count.unwrap_or(1);
    if count == 0 {
        return Err(tag(Error::spec("an order for no ropes")));
    }
    let tar = o
        .tarred
        .as_deref()
        .map(Level::parse)
        .transpose()
        .map_err(tag)?;
    if tar.is_some() {
        crate::tar::check_fibre(fib).map_err(tag)?;
    }
    let load = o
        .load
        .as_deref()
        .map(|l| units::read_positive(Dimension::Force, l))
        .transpose()
        .map_err(tag)?;
    let use_ = o
        .use_
        .as_deref()
        .map(knots::use_named)
        .transpose()
        .map_err(tag)?;
    Ok(Order {
        length: positive("a rope length", units::length(&o.length).map_err(tag)?).map_err(tag)?,
        id: id.clone(),
        customer: o.customer,
        spec,
        count,
        tar,
        ends,
        eye,
        due: o.due.as_deref().map(Date::parse).transpose().map_err(tag)?,
        load,
        use_,
        floats: o.floats.unwrap_or(false),
        exposure: o
            .exposure
            .as_deref()
            .map(crate::strength::Exposure::parse)
            .transpose()
            .map_err(tag)?,
    })
}

/// Read an order book from TOML text.
pub fn parse(text: &str) -> Result<Book> {
    let raw: RawBook =
        toml::from_str(text).map_err(|e| Error::spec(format!("not an order book: {e}")))?;
    let ropery = ropery(raw.ropery)?;
    let mut own: Vec<&'static Fibre> = Vec::new();
    for f in raw.fibre {
        let f = own_fibre(f)?;
        if own.iter().any(|x| x.name == f.name) {
            return Err(Error::spec(format!("fibre {} is defined twice", f.name)));
        }
        own.push(f);
    }
    let mut stock = Vec::new();
    for s in raw.stock {
        let f = find_fibre(&s.fibre, &own)?;
        if stock.iter().any(|x: &Stock| x.fibre.name == f.name) {
            return Err(Error::spec(format!("{} is stocked twice", f.name)));
        }
        if !(s.price.is_finite() && s.price >= 0.0) {
            return Err(Error::spec(format!("{} priced at {}", f.name, s.price)));
        }
        stock.push(Stock {
            fibre: f,
            held: units::read(Dimension::Mass, &s.held)?.max(0.0),
            price: s.price,
        });
    }
    let mut orders: Vec<Order> = Vec::new();
    for o in raw.order {
        let o = order(o, &own)?;
        if orders.iter().any(|x| x.id == o.id) {
            return Err(Error::spec(format!("order {} is in the book twice", o.id)));
        }
        orders.push(o);
    }
    Ok(Book {
        ropery,
        fibres: own,
        stock,
        orders,
    })
}

/// Read an order book from a file.
pub fn read(path: &std::path::Path) -> Result<Book> {
    let text = std::fs::read_to_string(path).map_err(|e| Error::io(path, e))?;
    parse(&text).map_err(|e| Error::io(path, e))
}

impl Order {
    /// The rope designed for this order.
    pub fn design(&self) -> Result<crate::design::Design> {
        crate::design::design(&self.spec)
            .map_err(|e| Error::spec(format!("order {}: {e}", self.id)))
    }

    /// Every rope of the order together, m.
    pub fn total_length(&self) -> f64 {
        self.length * self.count as f64
    }
}

impl Book {
    /// The stock of a fibre, if the store holds it.
    pub fn stock_of(&self, fibre: &Fibre) -> Option<&Stock> {
        self.stock.iter().find(|s| s.fibre.name == fibre.name)
    }

    /// An order by its id.
    pub fn order(&self, id: &str) -> Result<&Order> {
        self.orders
            .iter()
            .find(|o| o.id == id)
            .ok_or_else(|| Error::spec(format!("no order {id} in the book")))
    }
}
