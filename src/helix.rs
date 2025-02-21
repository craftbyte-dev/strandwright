//! The helix every yarn and strand of a laid rope follows.
//!
//! A helix is fixed by the radius it winds at and the length along the axis of one full turn,
//! the lay length. The lay angle is measured from the rope's axis, as a ropemaker looks along
//! a rope: a soft laid rope has a small angle and a long lay, a hard laid rope a steep angle
//! and a short one.

use std::f64::consts::{PI, TAU};

use crate::error::{positive, Error, Result};

/// A helix about a straight axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Helix {
    /// Radius of the helix, from the axis to the centre line of what winds on it, m.
    pub radius: f64,
    /// Length along the axis of one full turn, m.
    pub lay: f64,
}

impl Helix {
    /// A helix of a radius and a lay length.
    pub fn new(radius: f64, lay: f64) -> Result<Helix> {
        if !(radius.is_finite() && radius >= 0.0) {
            return Err(Error::range(format!("a helix radius cannot be {radius}")));
        }
        positive("a lay length", lay)?;
        Ok(Helix { radius, lay })
    }

    /// The helix at a radius that winds at an angle from the axis, in radians.
    pub fn from_angle(radius: f64, angle: f64) -> Result<Helix> {
        if !(angle > 0.0 && angle < PI / 2.0) {
            return Err(Error::range(format!(
                "a lay angle must lie between 0 and 90 degrees, not {:.1}",
                angle.to_degrees()
            )));
        }
        positive("a helix radius", radius)?;
        Helix::new(radius, lay_for_angle(radius, angle))
    }

    /// The angle from the axis, in radians.
    pub fn angle(&self) -> f64 {
        (TAU * self.radius / self.lay).atan()
    }

    /// The length of the centre line in one turn.
    pub fn turn_length(&self) -> f64 {
        (self.lay.powi(2) + (TAU * self.radius).powi(2)).sqrt()
    }

    /// Length along the helix for each unit of length along the axis: the take up.
    pub fn take_up(&self) -> f64 {
        1.0 / self.angle().cos()
    }

    /// Turns a metre along the axis.
    pub fn turns_per_metre(&self) -> f64 {
        1.0 / self.lay
    }

    /// Curvature of the centre line, 1/m: what bends a yarn as it winds.
    pub fn curvature(&self) -> f64 {
        let a = self.angle();
        if self.radius == 0.0 {
            0.0
        } else {
            a.sin().powi(2) / self.radius
        }
    }

    /// Twist of the helix's own frame, radians a metre of the centre line.
    pub fn torsion(&self) -> f64 {
        let a = self.angle();
        if self.radius == 0.0 {
            0.0
        } else {
            a.sin() * a.cos() / self.radius
        }
    }

    /// The angle at another radius on the same lay, as a yarn deeper in a strand sees it.
    pub fn angle_at(&self, radius: f64) -> f64 {
        (TAU * radius / self.lay).atan()
    }
}

/// The lay length that gives an angle in radians at a radius.
pub fn lay_for_angle(radius: f64, angle: f64) -> f64 {
    TAU * radius / angle.tan()
}

/// The radius at which `count` round members of a diameter, wound side by side on helices at
/// an angle from the axis, just touch one another. Each member cut square to the rope is an
/// ellipse stretched by the angle, which pushes them out further than flat circles would sit
/// (Costello's condition for helical wires in contact).
pub fn contact_radius(count: usize, diameter: f64, angle: f64) -> Result<f64> {
    if count < 2 {
        return Err(Error::range("members in contact need at least two of them"));
    }
    positive("a member diameter", diameter)?;
    if !(0.0..PI / 2.0).contains(&angle) {
        return Err(Error::range(format!(
            "a lay angle must lie between 0 and 90 degrees, not {:.1}",
            angle.to_degrees()
        )));
    }
    let cot = 1.0 / (PI / count as f64).tan();
    Ok(diameter / 2.0 * (1.0 + (cot / angle.cos()).powi(2)).sqrt())
}

/// The angle in radians and the radius at which `count` touching members lie for a lay
/// length, solved together since each moves the other.
pub fn contact_for_lay(count: usize, diameter: f64, lay: f64) -> Result<(f64, f64)> {
    positive("a lay length", lay)?;
    let mut angle = 0.0;
    for _ in 0..100 {
        let r = contact_radius(count, diameter, angle)?;
        let next = (TAU * r / lay).atan();
        if (next - angle).abs() < 1e-13 {
            return Ok((next, r));
        }
        angle = next;
    }
    Err(Error::NoConvergence {
        what: "the contact radius for a lay",
        iterations: 100,
    })
}
