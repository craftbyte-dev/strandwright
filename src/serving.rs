//! Worming, parcelling and serving a rope against chafe, and whipping its ends.
//!
//! The lays are first wormed, filled with small stuff so the rope is round; then parcelled,
//! wrapped with tarred canvas strips laid with the lay; then served, bound with marline turns
//! laid against the lay, hove taut with a serving mallet, each turn close against the last. A
//! whipping is a short serving of twine round a cut end to stop it fraying.

use std::f64::consts::PI;

use crate::error::{positive, Result};

/// Overlap of parcelling strips, as a share of the strip's width.
pub const PARCEL_OVERLAP: f64 = 0.5;
/// Thickness of the parcelling under the serving, m.
pub const PARCEL_THICKNESS: f64 = 0.0005;

/// What a served length takes.
#[derive(Debug, Clone, PartialEq)]
pub struct Serving {
    /// Length served, m.
    pub length: f64,
    /// Worming: small stuff laid in each lay, m.
    pub worming: f64,
    /// Parcelling: canvas strip, m.
    pub parcelling: f64,
    /// Serving: marline, m.
    pub marline: f64,
    /// Turns of marline.
    pub turns: f64,
}

/// The worming, parcelling and serving for a length of rope of a diameter with a number of
/// strands, parcelled with strip of a width and served with marline of a diameter.
pub fn serve(
    length: f64,
    diameter: f64,
    strands: usize,
    take_up: f64,
    strip: f64,
    marline: f64,
) -> Result<Serving> {
    positive("a served length", length)?;
    positive("a rope diameter", diameter)?;
    positive("a parcelling strip's width", strip)?;
    positive("a marline's diameter", marline)?;
    let worming = strands as f64 * length * take_up;
    // each turn of strip advances half its width, round a rope now as round as its diameter
    let parcel_turns = length / (strip * (1.0 - PARCEL_OVERLAP));
    let parcelling = parcel_turns * PI * diameter;
    let turns = length / marline;
    let marline_length = turns * PI * (diameter + 2.0 * PARCEL_THICKNESS + marline);
    Ok(Serving {
        length,
        worming,
        parcelling,
        marline: marline_length,
        turns,
    })
}

/// Twine for a whipping on a rope of a diameter: as long as the rope is wide, close turns of
/// twine of a diameter, and half a metre for the ends and the frapping turns.
pub fn whipping(diameter: f64, twine: f64) -> Result<f64> {
    positive("a rope diameter", diameter)?;
    positive("a twine's diameter", twine)?;
    let turns = (1.5 * diameter / twine).ceil();
    Ok(turns * PI * (diameter + twine) + 0.5)
}
