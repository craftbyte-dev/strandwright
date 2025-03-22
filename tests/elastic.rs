use strandwright::construction::Kind;
use strandwright::design::{self, Spec};
use strandwright::elastic::{self, Curve};
use strandwright::fibre;

fn curve(name: &str) -> Curve {
    let f = fibre::named(name).unwrap();
    let d = design::design(&Spec::new(Kind::Hawser, f, 0.024).unwrap()).unwrap();
    Curve::of(f, &d.geometry, 40_000.0).unwrap()
}

#[test]
fn rope_stretches_more_than_its_fibre() {
    let c = curve("manila");
    assert!((0.09..0.14).contains(&c.strain), "{}", c.strain);
    let n = curve("nylon");
    assert!((0.22..0.30).contains(&n.strain), "{}", n.strain);
    assert!(curve("hmpe").strain < 0.12);
}

#[test]
fn powers_by_fibre() {
    assert_eq!(elastic::power(fibre::named("hemp").unwrap()), 0.65);
    assert_eq!(elastic::power(fibre::named("polyester").unwrap()), 0.75);
    assert_eq!(elastic::power(fibre::named("aramid").unwrap()), 0.9);
}

#[test]
fn strain_and_load_invert() {
    let c = Curve::new(10_000.0, 0.2, 0.7).unwrap();
    for load in [0.0, 100.0, 2500.0, 9999.0, 10_000.0] {
        assert!((c.load_at(c.strain_at(load)) - load).abs() < 1e-6);
    }
    assert_eq!(c.strain_at(20_000.0), 0.2);
    assert_eq!(c.strain_at(-5.0), 0.0);
}

#[test]
fn the_curve_starts_soft_and_stiffens() {
    let c = Curve::new(10_000.0, 0.2, 0.7).unwrap();
    assert!(c.stiffness_at(1000.0) < c.stiffness_at(8000.0));
    // half the load gives more than half the strain
    assert!(c.strain_at(5000.0) > 0.1);
}

#[test]
fn energy_is_the_area_under_the_curve() {
    let c = Curve::new(10_000.0, 0.2, 0.7).unwrap();
    let e = strandwright::numeric::simpson(|s| c.load_at(s), 0.0, c.strain_at(6000.0), 2000);
    assert!((c.energy_to(6000.0) - e).abs() < 1e-3 * e);
    let p = 1.0 / 0.7;
    assert!((c.energy_to_break() - 10_000.0 * 0.2 / (1.0 + p)).abs() < 1e-9);
}

#[test]
fn stretch_of_a_length() {
    let c = Curve::new(10_000.0, 0.2, 1.0).unwrap();
    assert!((elastic::stretch(&c, 50.0, 5000.0).unwrap() - 5.0).abs() < 1e-12);
    assert!(elastic::stretch(&c, 0.0, 5000.0).is_err());
    assert!(elastic::stretch(&c, 10.0, -1.0).is_err());
}

#[test]
fn a_linear_rope_catches_a_fall_by_the_textbook_rule() {
    // a linear rope of stiffness k: F = W (1 + sqrt(1 + 2 k h / (W L)))
    let c = Curve::new(1e6, 0.2, 1.0).unwrap();
    let (l, m, h): (f64, f64, f64) = (10.0, 80.0, 2.0);
    let w: f64 = m * 9.80665;
    let k = 1e6 / 0.2;
    let expect = w * (1.0 + (1.0 + 2.0 * k * h / (w * l)).sqrt());
    let got = elastic::arrest(&c, l, m, h).unwrap().unwrap();
    assert!((got - expect).abs() < 1e-6 * expect, "{got} {expect}");
}

#[test]
fn a_long_fall_on_a_short_rope_breaks_it() {
    let c = curve("hmpe");
    assert_eq!(elastic::arrest(&c, 0.5, 500.0, 10.0).unwrap(), None);
    let n = curve("nylon");
    assert!(elastic::arrest(&n, 20.0, 100.0, 1.0).unwrap().is_some());
    assert!(elastic::arrest(&n, 20.0, 0.0, 1.0).is_err());
}

#[test]
fn natural_rope_keeps_more_of_its_stretch() {
    let c = Curve::new(10_000.0, 0.2, 1.0).unwrap();
    let m = fibre::named("manila").unwrap();
    let p = fibre::named("polyester").unwrap();
    assert!(
        elastic::set(&c, m, 10.0, 5000.0).unwrap() > elastic::set(&c, p, 10.0, 5000.0).unwrap()
    );
}

#[test]
fn bad_curves_are_refused() {
    assert!(Curve::new(0.0, 0.2, 0.7).is_err());
    assert!(Curve::new(1.0, 0.0, 0.7).is_err());
    assert!(Curve::new(1.0, 0.2, 1.5).is_err());
    assert!(Curve::new(1.0, 0.2, 0.1).is_err());
}
