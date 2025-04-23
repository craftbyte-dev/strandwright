//! What each order costs to make and what to charge for it.
//!
//! Each run's fibre, tar and hours are shared among the ropes laid in it by their length. The
//! hours on the walk are paid for the whole crew; the spinning frames want one hand each. The
//! overhead is laid on the labour, and the margin on the whole cost.

use crate::book::Book;
use crate::error::Result;
use crate::plan::Run;
use crate::schedule;
use crate::walk;

/// What one order costs, in the ropery's currency.
#[derive(Debug, Clone, PartialEq)]
pub struct Costing {
    pub order: String,
    pub fibre: f64,
    pub tar: f64,
    pub labour: f64,
    pub overhead: f64,
    /// Rope made for the order, m.
    pub length: f64,
    /// True when the fibre is not in the store's price list.
    pub unpriced: bool,
    margin: f64,
}

impl Costing {
    /// Fibre, tar, labour and overhead together.
    pub fn cost(&self) -> f64 {
        self.fibre + self.tar + self.labour + self.overhead
    }

    /// The price to charge: cost and margin.
    pub fn price(&self) -> f64 {
        self.cost() * (1.0 + self.margin)
    }

    /// The price of a metre of finished rope.
    pub fn per_metre(&self) -> f64 {
        self.price() / self.length
    }
}

/// The costing of every order in the book, in the book's order.
pub fn costings(book: &Book, runs: &[Run]) -> Result<Vec<Costing>> {
    let r = &book.ropery;
    let mut out: Vec<Costing> = book
        .orders
        .iter()
        .map(|o| Costing {
            order: o.id.clone(),
            fibre: 0.0,
            tar: 0.0,
            labour: 0.0,
            overhead: 0.0,
            length: o.total_length(),
            unpriced: false,
            margin: r.margin,
        })
        .collect();
    for run in runs {
        let d = &run.design;
        let w = schedule::work(book, run)?;
        let hawsers = if d.geometry.cable.is_some() { 3 } else { 1 };
        let yarns = d.rope.construction.kind.strands() * hawsers * d.rope.yarns;
        let yarn_kg = yarns as f64 * run.drawn * d.rope.yarn_tex * 1e-6;
        let fibre_kg = yarn_kg / (1.0 - walk::spinning_waste(&d.rope));
        let price = book.stock_of(d.rope.fibre).map(|s| s.price);
        let labour = (w.walk() * r.crew as f64 + w.spinning) * r.wage;
        let cut_total: f64 = run.pieces.iter().map(|p| p.cut).sum();
        for p in &run.pieces {
            let share = p.cut / cut_total;
            let order = book.order(&p.order)?;
            let c = out
                .iter_mut()
                .find(|c| c.order == p.order)
                .expect("every piece has its order");
            c.fibre += fibre_kg * share * price.unwrap_or(0.0);
            c.unpriced |= price.is_none();
            if let Some(level) = order.tar {
                let taken = yarn_kg * share * level.take_up();
                c.tar += crate::tar::kettle_charge(taken) * r.tar_price;
            }
            c.labour += labour * share;
            c.overhead += labour * share * r.overhead;
        }
    }
    Ok(out)
}
