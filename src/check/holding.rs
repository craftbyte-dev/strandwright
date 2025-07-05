//! Rules about what each rope holds, how it behaves under load, and the weather it works in.

use super::{Finding, Severity};
use crate::book::Book;
use crate::error::Result;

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
pub(super) fn strength_rules(book: &Book, found: &mut Vec<Finding>) -> Result<()> {
    for o in &book.orders {
        let id = Some(o.id.as_str());
        if o.load.is_some() && o.use_.is_none() {
            found.push(Finding::new(
                Severity::Warning,
                id,
                "use",
                "a load with no use given is taken as static, a factor of five; say what the rope is for".to_string(),
            ));
        }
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
pub(super) fn weather_rules(book: &Book, found: &mut Vec<Finding>) {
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
