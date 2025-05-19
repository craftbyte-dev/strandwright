use std::f64::consts::PI;

use strandwright::winding::{self, Reel};

#[test]
fn a_coils_volume_holds_its_rope() {
    let c = winding::coil(220.0, 0.024, 0.4, 0.5).unwrap();
    let ring = PI / 4.0 * (c.outside.powi(2) - c.inside.powi(2)) * c.height;
    let rope = 220.0 * PI / 4.0 * 0.024f64.powi(2);
    assert!((rope / ring - winding::COIL_FILL).abs() < 1e-12);
    assert!(c.outside > c.inside);
}

#[test]
fn a_longer_rope_makes_a_bigger_coil() {
    let a = winding::coil(100.0, 0.02, 0.3, 0.4).unwrap();
    let b = winding::coil(200.0, 0.02, 0.3, 0.4).unwrap();
    assert!(b.outside > a.outside);
}

#[test]
fn bad_coils_are_refused() {
    assert!(winding::coil(0.0, 0.02, 0.3, 0.4).is_err());
    assert!(winding::coil(10.0, 0.02, 0.3, 0.01).is_err());
    assert!(winding::coil(10.0, 0.02, 0.0, 0.4).is_err());
}

#[test]
fn a_reel_fills_layer_by_layer() {
    let r = Reel::new(1.0, 0.4, 0.5).unwrap();
    let layers = r.layers(0.02).unwrap();
    assert_eq!(layers[0].turns, 25);
    assert!((layers[0].pitch - 0.42).abs() < 1e-12);
    assert!((layers[1].pitch - 0.46).abs() < 1e-12);
    // the outermost layer keeps two diameters clear of the rim
    let last = layers.last().unwrap();
    assert!(last.pitch + 0.02 <= 1.0 - 4.0 * 0.02 + 1e-12);
    assert_eq!(layers.len(), 13);
    let total: f64 = layers.iter().map(|l| l.length).sum();
    assert!((r.capacity(0.02).unwrap() - total).abs() < 1e-9);
}

#[test]
fn winding_a_length_counts_its_layers() {
    let r = Reel::new(1.0, 0.4, 0.5).unwrap();
    let first = r.layers(0.02).unwrap()[0].length;
    assert_eq!(r.wind(0.02, first * 0.5).unwrap().0, 1);
    assert_eq!(r.wind(0.02, first * 1.5).unwrap().0, 2);
    let cap = r.capacity(0.02).unwrap();
    assert!(r.wind(0.02, cap * 0.999).is_ok());
    let e = r.wind(0.02, cap * 1.01).unwrap_err().to_string();
    assert!(e.contains("will not go on the reel"), "{e}");
}

#[test]
fn bad_reels_are_refused() {
    assert!(Reel::new(0.4, 0.5, 0.5).is_err());
    assert!(Reel::new(1.0, 0.4, 0.0).is_err());
    let r = Reel::new(1.0, 0.4, 0.01).unwrap();
    assert!(r.layers(0.02).is_err());
    assert!(r.wind(0.005, 0.0).is_err());
    let tight = Reel::new(0.45, 0.4, 0.5).unwrap();
    assert!(tight.layers(0.02).unwrap().is_empty());
}

#[test]
fn a_reel_bigger_than_a_cable_drum_is_refused() {
    assert!(Reel::new(1e11, 0.4, 0.5).is_err());
    assert!(Reel::new(1.0, 0.4, 50.0).is_err());
    assert!(Reel::new(10.0, 0.4, 0.5).is_ok());
}
