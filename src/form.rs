//! The form of a laid rope: how its outer yarns look, and how it turns when it takes a load.
//!
//! When a rope is pulled, each stage's twist tries to come out. The strands, wound round the
//! rope's axis, turn it one way; the yarns, wound round each strand's axis, turn it the other;
//! the fibres in each yarn turn it back again. What is left over is the rope's torque. Laid
//! rope is never quite balanced: the strands win, which is why a hanging three strand rope
//! spins out its lay under a load unless its ends are held.
//!
//! The torque of each stage is its share of the tension times the mean lever arm of its
//! members times the tangent of their angle. For members spread evenly across a section the
//! angle grows with the radius, and the mean of radius times tangent is half the outer radius
//! times the outer tangent.

use crate::error::{Error, Result};
use crate::numeric;
use crate::rope::Rope;

/// The rope's torque under tension as a fraction of tension times diameter. Positive means
/// the rope turns to undo its own lay.
pub fn torque_factor(rope: &Rope) -> Result<f64> {
    let g = rope.geometry()?;
    let a = rope.angles;
    let rope_arm = g.lay_radius * a.lay.tan();
    let strand_arm = g.strand_diameter / 4.0 * a.strand.tan();
    let yarn_arm = g.yarn_diameter / 4.0 * a.yarn.tan();
    let mut net = rope_arm - strand_arm + yarn_arm;
    if let Some(c) = g.cable {
        // a cable's hawsers wind against the hawser's strands
        net = c.radius * a.cable.tan() - net;
    }
    Ok(net / g.diameter)
}

/// The torque in newton metres a rope makes under a tension in newtons.
pub fn torque(rope: &Rope, tension: f64) -> Result<f64> {
    let g = rope.geometry()?;
    Ok(torque_factor(rope)? * tension * g.diameter)
}

/// The angle the yarns on the outside of the rope make with its axis, in degrees: the strand
/// angle less the lay angle, since the two wind opposite ways. Near nought the outer yarns
/// run straight along the rope, which is how a well formed rope looks.
pub fn surface_yarn_degrees(rope: &Rope) -> f64 {
    (rope.angles.strand - rope.angles.lay).to_degrees()
}

/// How a rope will behave under load, from its torque factor.
pub fn behaviour(factor: f64) -> &'static str {
    let f = factor.abs();
    if f < 0.03 {
        "steady under load"
    } else if f < 0.08 {
        "turns slowly under load"
    } else {
        "unlays under load; hold or seize both ends"
    }
}

/// How a rope looks, from the angle of its outer yarns.
pub fn looks(surface_degrees: f64) -> &'static str {
    if surface_degrees.abs() <= 4.0 {
        "well formed: the outer yarns run along the rope"
    } else if surface_degrees > 0.0 {
        "strands hard for the lay: the rope will kink when slack"
    } else {
        "strands slack for the lay: the yarns stand proud and wear"
    }
}

/// The strand angle in radians that would leave the rope with no torque, holding the yarn
/// and lay angles; none when no strand angle short of 60 degrees does it.
pub fn balanced_strand_angle(rope: &Rope) -> Result<Option<f64>> {
    let mut probe = rope.clone();
    let lo = 1f64.to_radians();
    let hi = 59f64.to_radians();
    let mut f = |a: f64| {
        probe.angles.strand = a;
        torque_factor(&probe).unwrap_or(f64::NAN)
    };
    let (flo, fhi) = (f(lo), f(hi));
    if !(flo.is_finite() && fhi.is_finite()) {
        return Err(Error::range("the torque could not be worked out"));
    }
    if flo.signum() == fhi.signum() {
        return Ok(None);
    }
    numeric::root("the balanced strand angle", f, lo, hi).map(Some)
}

/// Turns a metre a freely hanging rope takes out of its lay under a tension, for a rope whose
/// torsional stiffness is `stiffness` newton metres squared: torque over stiffness, in turns.
pub fn spin(rope: &Rope, tension: f64, stiffness: f64) -> Result<f64> {
    crate::error::positive("a torsional stiffness", stiffness)?;
    Ok(torque(rope, tension)? / stiffness / std::f64::consts::TAU)
}
