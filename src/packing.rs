//! How yarns pack into a strand and strands into a rope.
//!
//! Yarns go into a strand through a register plate, a disc drilled with holes in rings round a
//! centre hole, and on through a forming tube that closes them up. The plate's rings hold as
//! many yarns as fit side by side at that radius. Once closed up the yarns flatten against one
//! another, so a strand packs closer than round yarns would; its diameter comes from the
//! fibre it holds and how full its section is.

use std::f64::consts::PI;

use crate::error::{positive, Error, Result};
use crate::helix;

/// How full a closed strand's section is of yarn, the yarns flattened by the forming tube.
pub const YARN_PACKING: f64 = 0.9;

/// How far a laid rope closes up below the figure for round strands: laying pulls the strands
/// together and flattens their sides, so the rope girths about a tenth less than round
/// strands touching would.
pub const CLOSING: f64 = 0.9;

/// The yarns a ring of a register plate holds, ring 0 being the single centre hole: as many
/// round yarns as fit edge to edge on a circle `ring` yarn diameters out.
pub fn ring_capacity(ring: usize) -> usize {
    if ring == 0 {
        1
    } else {
        (PI / (0.5 / ring as f64).asin() + 1e-9).floor() as usize
    }
}

/// The rings a register plate needs for a number of yarns, counting the centre as one.
pub fn rings_for(yarns: usize) -> usize {
    let mut held = 0;
    let mut rings = 0;
    while held < yarns {
        held += ring_capacity(rings);
        rings += 1;
    }
    rings
}

/// How many yarns go through each ring of the plate, centre first. The yarns are shared over
/// the rings in proportion to what each ring holds, so the strand closes up round.
pub fn plate(yarns: usize) -> Result<Vec<usize>> {
    if yarns == 0 {
        return Err(Error::range("a strand needs at least one yarn"));
    }
    let rings = rings_for(yarns);
    let caps: Vec<usize> = (0..rings).map(ring_capacity).collect();
    let total: usize = caps.iter().sum();
    let mut share: Vec<usize> = caps.iter().map(|&c| c * yarns / total).collect();
    let mut left = yarns - share.iter().sum::<usize>();
    // hand the yarns left over to the rings with the largest remainders, outside first
    let mut order: Vec<usize> = (0..rings).collect();
    order.sort_by_key(|&i| {
        (
            std::cmp::Reverse(caps[i] * yarns % total),
            std::cmp::Reverse(i),
        )
    });
    for i in order {
        if left == 0 {
            break;
        }
        if share[i] < caps[i] {
            share[i] += 1;
            left -= 1;
        }
    }
    Ok(share)
}

/// The centre of every hole in use on a plate for holes of a pitch, ring by ring, in metres.
pub fn holes(yarns: usize, pitch: f64) -> Result<Vec<(f64, f64)>> {
    positive("a hole pitch", pitch)?;
    let mut out = Vec::with_capacity(yarns);
    for (ring, &n) in plate(yarns)?.iter().enumerate() {
        let r = ring as f64 * pitch;
        for k in 0..n {
            let a = std::f64::consts::TAU * k as f64 / n as f64;
            out.push((r * a.cos(), r * a.sin()));
        }
    }
    Ok(out)
}

/// The diameter of a strand holding yarns of a total count in tex, of fibre of a density in
/// kg/m3 packed to a share in each yarn, the yarns laid in the strand at a mean angle in
/// radians. Cut square, an oblique yarn shows a longer section, so the angle widens the
/// strand.
pub fn strand_diameter(total_tex: f64, density: f64, yarn_packing: f64, angle: f64) -> Result<f64> {
    positive("a strand count", total_tex)?;
    positive("a fibre density", density)?;
    positive("a yarn packing", yarn_packing)?;
    let fibre_area = total_tex * 1e-6 / density / angle.cos();
    Ok((4.0 * fibre_area / (PI * yarn_packing * YARN_PACKING)).sqrt())
}

/// The diameter of a rope of `strands` touching strands of a diameter laid at an angle.
pub fn rope_diameter(strands: usize, strand: f64, angle: f64) -> Result<f64> {
    Ok(2.0 * helix::contact_radius(strands, strand, angle)? + strand)
}

/// The heart a four strand rope needs to fill the hole at its centre: the gap the strands
/// leave between them, as a diameter.
pub fn heart_diameter(strands: usize, strand: f64, angle: f64) -> Result<f64> {
    Ok((2.0 * helix::contact_radius(strands, strand, angle)? - strand).max(0.0))
}

/// The share of a rope's circle that is strand, cut square to the rope.
pub fn rope_fill(strands: usize, strand: f64, angle: f64) -> Result<f64> {
    let d = rope_diameter(strands, strand, angle)?;
    Ok(strands as f64 * strand * strand / angle.cos() / (d * d))
}
