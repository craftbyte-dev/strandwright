use std::f64::consts::PI;

use strandwright::fibre;
use strandwright::yarn::{self, Hand, Yarn};

fn manila(tex: f64, twist: f64) -> Yarn {
    Yarn::new(fibre::named("manila").unwrap(), tex, twist).unwrap()
}

#[test]
fn diameter_follows_count_density_and_packing() {
    // 3000 tex manila packed 0.7: 3 g/m over 1500 kg/m3 is 2 mm2 of fibre, 2.86 mm2 of yarn
    let y = manila(3000.0, 0.0);
    let area = PI * y.diameter().powi(2) / 4.0;
    assert!((area - 2.857e-6).abs() < 1e-9, "{area}");
    assert!((y.diameter() - 1.907e-3).abs() < 1e-5);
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
    assert_eq!(yarn::default_packing(fibre::named("manila").unwrap()), 0.7);
    assert_eq!(yarn::default_packing(fibre::named("nylon").unwrap()), 0.8);
    let y = manila(1000.0, 10.0).packed(0.8).unwrap();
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

fn named(name: &str, tex: f64, twist: f64) -> Yarn {
    Yarn::new(fibre::named(name).unwrap(), tex, twist).unwrap()
}

#[test]
fn an_untwisted_staple_yarn_has_no_strength() {
    let y = named("hemp", 3000.0, 0.0);
    assert_eq!(y.grip(), 0.0);
    assert_eq!(y.breaking_force(), 0.0);
}

#[test]
fn a_filament_yarn_is_strongest_untwisted() {
    let y = named("polyester", 1100.0, 0.0);
    assert_eq!(y.critical_angle(), 0.0);
    assert_eq!(y.grip(), 1.0);
    assert!((y.efficiency() - 0.9).abs() < 1e-12);
    assert_eq!(y.optimum_twist(), 0.0);
    assert!(named("polyester", 1100.0, 100.0).tenacity() < y.tenacity());
}

#[test]
fn strength_rises_to_an_optimum_then_falls() {
    let y = named("manila", 3000.0, 0.0);
    let best = y.optimum_twist();
    let at = |t: f64| y.with_twist(t).unwrap().efficiency();
    assert!(best > 0.0);
    assert!(at(best) > at(best * 0.5));
    assert!(at(best) > at(best * 1.8));
}

#[test]
fn a_rope_yarn_is_best_at_a_lower_angle_than_cotton() {
    let rope = named("hemp", 3000.0, 0.0);
    let cotton = named("cotton", 30.0, 0.0);
    let angle = |y: &Yarn| {
        y.with_twist(y.optimum_twist())
            .unwrap()
            .surface_angle()
            .to_degrees()
    };
    let (a, b) = (angle(&rope), angle(&cotton));
    assert!((8.0..20.0).contains(&a), "rope yarn optimum at {a} degrees");
    assert!((18.0..32.0).contains(&b), "cotton optimum at {b} degrees");
}

#[test]
fn optimum_efficiency_of_a_rope_yarn_is_about_half() {
    let y = named("manila", 3000.0, 0.0);
    let best = y.with_twist(y.optimum_twist()).unwrap();
    let e = best.efficiency();
    assert!((0.5..0.7).contains(&e), "{e}");
    assert!((best.breaking_force() - best.tenacity() * 3000.0).abs() < 1e-9);
}

#[test]
fn with_twist_keeps_packing_and_hand() {
    let mut y = named("sisal", 2000.0, 10.0).packed(0.65).unwrap();
    y.hand = Hand::S;
    let z = y.with_twist(30.0).unwrap();
    assert_eq!(z.packing, 0.65);
    assert_eq!(z.hand, Hand::S);
    assert_eq!(z.twist, 30.0);
    assert!(y.with_twist(-1.0).is_err());
}

#[test]
fn bundles_of_filament_keep_more_strength() {
    assert!(
        yarn::bundle_efficiency(fibre::named("nylon").unwrap())
            > yarn::bundle_efficiency(fibre::named("hemp").unwrap())
    );
}

#[test]
fn an_uneven_yarn_breaks_at_its_thin_places() {
    assert_eq!(yarn::evenness_factor(0.0).unwrap(), 1.0);
    assert!((yarn::evenness_factor(0.1).unwrap() - 0.8).abs() < 1e-12);
    assert!((yarn::thinnest(3000.0, 0.05).unwrap() - 2700.0).abs() < 1e-9);
    assert!(yarn::evenness_factor(0.5).is_err());
    assert!(yarn::evenness_factor(-0.1).is_err());
    assert!(yarn::evenness_factor(f64::NAN).is_err());
}
