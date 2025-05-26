//! The laying top and the sledge.
//!
//! The top is a cone of hard wood with a groove along it for each strand. It is set between
//! the strands at the sledge end, and as the laying hook turns the strands close up behind it
//! into rope, pushing it up the walk towards the head: one lay length for each turn of the
//! hook. The sledge at the foot carries the laying hook and is weighted so its drag on the
//! floor keeps the strands taut while they close, about a fiftieth of the rope's strength.

use std::f64::consts::PI;

use crate::error::{positive, Result};
use crate::rope::Geometry;

/// Groove diameter over strand diameter: room to run without nipping.
pub const GROOVE: f64 = 1.15;
/// Tension kept on the rope while laying, as a share of its breaking force.
pub const LAYING_TENSION: f64 = 0.02;
/// Friction of a sledge's runners on a walk's floor.
pub const RUNNERS: f64 = 0.4;

/// A top and a sledge fitted to a rope.
#[derive(Debug, Clone, PartialEq)]
pub struct Rig {
    /// Diameter of each groove, m.
    pub groove: f64,
    /// Diameter of the top at its big end, across the groove bottoms' circle, m.
    pub top: f64,
    /// Length of the top, m.
    pub length: f64,
    /// Tension on the rope while laying, N.
    pub tension: f64,
    /// Weight to load on the sledge, kg.
    pub sledge: f64,
}

/// The top and sledge for a rope of a geometry and breaking force in newtons.
pub fn rig(g: &Geometry, breaking: f64) -> Result<Rig> {
    positive("a breaking force", breaking)?;
    let groove = GROOVE * g.strand_diameter;
    let top = 2.0 * g.lay_radius + groove;
    let tension = LAYING_TENSION * breaking;
    Ok(Rig {
        groove,
        top,
        length: 2.5 * top,
        tension,
        sledge: tension / (RUNNERS * crate::units::G),
    })
}

/// The top's pace up the walk, m a minute, at a laying hook speed in turns a minute.
pub fn top_pace(g: &Geometry, laying_rpm: f64) -> Result<f64> {
    positive("a laying hook speed", laying_rpm)?;
    Ok(laying_rpm * g.lay_length)
}

/// The surface speed of a strand as it runs into its groove, m a minute: the turn of the
/// strand round the rope at the top's big end.
pub fn groove_speed(g: &Geometry, laying_rpm: f64) -> Result<f64> {
    let pace = top_pace(g, laying_rpm)?;
    Ok((pace.powi(2) + (laying_rpm * PI * 2.0 * g.lay_radius).powi(2)).sqrt())
}
