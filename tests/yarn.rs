use std::f64::consts::PI;

use strandwright::fibre;
use strandwright::yarn::{self, Hand, Yarn};

fn manila(tex: f64, twist: f64) -> Yarn {
    Yarn::new(fibre::named("manila").unwrap(), tex, twist).unwrap()
}

#[test]
fn diameter_follows_count_density_and_packing() {
    // 3000 tex manila packed 0.6: 3 g/m over 1500 kg/m3 is 2 mm2 of fibre, 3.33 mm2 of yarn
    let y = manila(3000.0, 0.0);
    let area = PI * y.diameter().powi(2) / 4.0;
    assert!((area - 3.333e-6).abs() < 1e-9, "{area}");
    assert!((y.diameter() - 2.06e-3).abs() < 1e-5);
}

#[test]
fn four_times_the_count_is_twice_the_diameter() {
    let a = manila(1000.0, 50.0).diameter();
    let b = manila(4000.0, 50.0).diameter();
    assert!((b / a - 2.0).abs() < 1e-12);
}

#[test]
fn surface_angle_comes_from_twist_and_diameter() {
    let y = manila(3000.0, 40.0);
    let expect = (PI * y.diameter() * 40.0).atan();
    assert!((y.surface_angle() - expect).abs() < 1e-15);
    assert_eq!(manila(3000.0, 0.0).surface_angle(), 0.0);
}

#[test]
fn twist_for_an_angle_round_trips() {
    let y = manila(2500.0, 0.0);
    let t = yarn::twist_for_angle(20f64.to_radians(), y.diameter());
    let back = manila(2500.0, t).surface_angle().to_degrees();
    assert!((back - 20.0).abs() < 1e-9);
}

#[test]
fn equal_twist_factors_give_equal_angles() {
    let k = 2500.0;
    let a = manila(900.0, yarn::twist_for_factor(k, 900.0));
    let b = manila(3600.0, yarn::twist_for_factor(k, 3600.0));
    assert!((a.surface_angle() - b.surface_angle()).abs() < 1e-12);
    assert!((a.twist_factor() - k).abs() < 1e-9);
}

#[test]
fn obliquity_and_retraction_at_known_angles() {
    assert_eq!(yarn::mean_cos_squared(0.0), 1.0);
    // at 45 degrees ln 2 of the strength pulls along the yarn
    assert!((yarn::mean_cos_squared(PI / 4.0) - 2f64.ln()).abs() < 1e-12);
    assert!((yarn::retraction(PI / 3.0) - 1.5).abs() < 1e-12);
    assert_eq!(yarn::retraction(0.0), 1.0);
    let tiny = yarn::mean_cos_squared(1e-6);
    assert!(tiny <= 1.0 && tiny > 0.999_999);
}

#[test]
fn obliquity_falls_as_twist_rises() {
    let mut last = 1.0;
    for t in [10.0, 30.0, 60.0, 100.0, 200.0] {
        let o = manila(3000.0, t).obliquity();
        assert!(o < last);
        last = o;
    }
    assert!(manila(3000.0, 200.0).retraction() > manila(3000.0, 50.0).retraction());
}

#[test]
fn filament_yarns_pack_closer() {
    assert_eq!(yarn::default_packing(fibre::named("manila").unwrap()), 0.6);
    assert_eq!(yarn::default_packing(fibre::named("nylon").unwrap()), 0.75);
    let y = manila(1000.0, 10.0).packed(0.75).unwrap();
    assert!(y.diameter() < manila(1000.0, 10.0).diameter());
    assert!(manila(1000.0, 10.0).packed(0.95).is_err());
    assert!(manila(1000.0, 10.0).packed(0.05).is_err());
}

#[test]
fn bad_yarns_are_refused() {
    let f = fibre::named("hemp").unwrap();
    assert!(Yarn::new(f, 0.0, 10.0).is_err());
    assert!(Yarn::new(f, 100.0, -1.0).is_err());
    assert!(Yarn::new(f, 100.0, f64::NAN).is_err());
    assert!(Yarn::new(f, f64::INFINITY, 1.0).is_err());
}

#[test]
fn hands_read_and_turn() {
    assert_eq!(Hand::parse("right").unwrap(), Hand::Z);
    assert_eq!(Hand::parse(" s ").unwrap(), Hand::S);
    assert_eq!(Hand::Z.opposite(), Hand::S);
    assert_eq!(Hand::S.letter(), "S");
    assert!(Hand::parse("up").is_err());
}

#[test]
fn a_cotton_multiplier_of_four_is_a_tex_factor_near_3830() {
    let k = yarn::factor_from_multiplier(4.0);
    assert!((k - 3826.8).abs() < 1.0, "{k}");
}
