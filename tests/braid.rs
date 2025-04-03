use std::f64::consts::PI;

use strandwright::braid::{self, Braid};
use strandwright::fibre;

fn braid(strands: usize, mm: f64, deg: f64) -> Braid {
    Braid::new(
        fibre::named("polyester").unwrap(),
        strands,
        mm / 1e3,
        deg.to_radians(),
    )
    .unwrap()
}

#[test]
fn patterns_by_strand_count() {
    assert!(braid::pattern(8).unwrap().contains("plait"));
    assert!(braid::pattern(12).unwrap().contains("twelve"));
    assert!(braid::pattern(16).is_ok());
    assert!(braid::pattern(9).is_err());
}

#[test]
fn lay_and_picks_follow_the_angle() {
    let b = braid(12, 20.0, 20.0);
    assert!((b.lay() - PI * 0.02 / 20f64.to_radians().tan()).abs() < 1e-12);
    assert!((b.picks_per_metre() - 6.0 / b.lay()).abs() < 1e-12);
    assert!((b.take_up() - 1.0 / 20f64.to_radians().cos()).abs() < 1e-12);
    let steep = braid(12, 20.0, 30.0);
    assert!(steep.picks_per_metre() > b.picks_per_metre());
}

#[test]
fn strands_add_up_to_the_weight() {
    let b = braid(8, 24.0, 18.0);
    let total = b.strand_tex() * 8.0 * b.take_up() * 1e-6;
    assert!((total - b.mass()).abs() < 1e-12);
}

#[test]
fn a_flatter_braid_is_stronger() {
    let flat = braid(12, 20.0, 15.0);
    let steep = braid(12, 20.0, 35.0);
    assert!(flat.efficiency() > steep.efficiency());
    assert!(flat.breaking_force(0.6) > 0.0);
}

#[test]
fn bad_braids_are_refused() {
    let f = fibre::named("nylon").unwrap();
    assert!(Braid::new(f, 12, 0.0, 0.3).is_err());
    assert!(Braid::new(f, 12, 0.02, 0.01).is_err());
    assert!(Braid::new(f, 12, 0.02, 1.0).is_err());
    assert!(Braid::new(f, 7, 0.02, 0.3).is_err());
}
