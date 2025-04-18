//! Planning the walk: which ropes are laid together in one run, and the yarn and fibre the
//! whole book needs.
//!
//! Ropes of the same make can be laid as one long rope and cut apart, so the plan packs each
//! make's ropes into as few runs of the walk as will hold them, the longest first. A rope too
//! long for the walk gets a run of its own, longer than the walk, which the check refuses.

use crate::book::{Book, Order};
use crate::design::Design;
use crate::error::Result;
use crate::splice;
use crate::walk;

/// Rope allowed between pieces laid in one run for cutting and whipping, m.
pub const CUT_ALLOWANCE: f64 = 0.5;

/// One rope to be cut from a run.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub order: String,
    /// Which rope of the order, from one.
    pub number: usize,
    /// Finished rope to cut, splices included, m.
    pub cut: f64,
}

/// One run of the walk.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub design: Design,
    pub pieces: Vec<Piece>,
    /// Finished rope the run must make, pieces and cuts between, m.
    pub rope: f64,
    /// Yarn drawn out for it, m.
    pub drawn: f64,
}

impl Run {
    /// True when the run needs more walk than the ropery has.
    pub fn too_long(&self, walk: &walk::Walk) -> bool {
        self.drawn > walk.length + 1e-9
    }

    /// The orders whose ropes are in the run, in the order they first appear.
    pub fn orders(&self) -> Vec<&str> {
        let mut v: Vec<&str> = Vec::new();
        for p in &self.pieces {
            if !v.contains(&p.order.as_str()) {
                v.push(&p.order);
            }
        }
        v
    }
}

/// The finished length to cut for one rope of an order, its splices included.
pub fn cut_length(order: &Order, design: &Design) -> Result<f64> {
    let g = &design.geometry;
    let lay = g.cable.map_or(g.lay_length, |c| c.lay);
    let mut made = Vec::new();
    for &k in &order.ends {
        let eye = if k == splice::Kind::Eye {
            order.eye
        } else {
            None
        };
        made.push(splice::splice(k, order.spec.fibre, g.diameter, lay, eye)?);
    }
    let refs: Vec<&splice::Splice> = made.iter().collect();
    splice::cut_length(order.length, &refs)
}

/// A key that is the same for two orders whose ropes can be laid together.
fn make_key(d: &Design) -> String {
    let r = &d.rope;
    format!(
        "{} {:?} {:?} {:.6} {} {:.3} {:.3} {:.3}",
        r.fibre.name,
        r.construction.kind,
        r.construction.lay,
        r.yarn_tex,
        r.yarns,
        r.angles.yarn,
        r.angles.strand,
        r.angles.lay
    )
}

/// Pack every order's ropes into runs of the walk.
pub fn runs(book: &Book) -> Result<Vec<Run>> {
    let w = &book.ropery.walk;
    let mut makes: Vec<(String, Design, Vec<Piece>)> = Vec::new();
    for o in &book.orders {
        let d = o.design()?;
        let cut = cut_length(o, &d)?;
        let key = make_key(&d);
        let pieces = (1..=o.count).map(|number| Piece {
            order: o.id.clone(),
            number,
            cut,
        });
        match makes.iter_mut().find(|m| m.0 == key) {
            Some(m) => m.2.extend(pieces),
            None => makes.push((key, d, pieces.collect())),
        }
    }
    let mut out = Vec::new();
    for (_, design, mut pieces) in makes {
        let room = walk::rope_from_walk(w, &design.geometry);
        pieces.sort_by(|a, b| b.cut.total_cmp(&a.cut));
        let mut bins: Vec<(f64, Vec<Piece>)> = Vec::new();
        for p in pieces {
            let fits = bins
                .iter_mut()
                .find(|(used, _)| used + CUT_ALLOWANCE + p.cut <= room + 1e-9);
            match fits {
                Some((used, list)) => {
                    *used += CUT_ALLOWANCE + p.cut;
                    list.push(p);
                }
                None => bins.push((p.cut, vec![p])),
            }
        }
        for (rope, pieces) in bins {
            let drawn = walk::walk_for_rope(rope, w.end_waste, &design.geometry)?;
            out.push(Run {
                design: design.clone(),
                pieces,
                rope,
                drawn,
            });
        }
    }
    Ok(out)
}

/// What the book needs of one fibre.
#[derive(Debug, Clone, PartialEq)]
pub struct Need {
    pub fibre: &'static crate::fibre::Fibre,
    /// Yarn to spin, kg.
    pub yarn: f64,
    /// Fibre to take from the store, spinning waste included, kg.
    pub fibre_mass: f64,
    /// Held in the store, kg.
    pub held: f64,
}

impl Need {
    /// Fibre to buy, kg; nothing when the store holds enough.
    pub fn short(&self) -> f64 {
        (self.fibre_mass - self.held).max(0.0)
    }
}

/// The yarn and fibre every run needs, fibre by fibre.
pub fn needs(book: &Book, runs: &[Run]) -> Vec<Need> {
    let mut out: Vec<Need> = Vec::new();
    for run in runs {
        let r = &run.design.rope;
        let hawsers = if run.design.geometry.cable.is_some() {
            3
        } else {
            1
        };
        let yarns = r.construction.kind.strands() * hawsers * r.yarns;
        let yarn = yarns as f64 * run.drawn * r.yarn_tex * 1e-6;
        let fibre_mass = yarn / (1.0 - walk::spinning_waste(r));
        match out.iter_mut().find(|n| n.fibre.name == r.fibre.name) {
            Some(n) => {
                n.yarn += yarn;
                n.fibre_mass += fibre_mass;
            }
            None => out.push(Need {
                fibre: r.fibre,
                yarn,
                fibre_mass,
                held: book.stock_of(r.fibre).map_or(0.0, |s| s.held),
            }),
        }
    }
    out
}
