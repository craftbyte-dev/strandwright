mod common;

use strandwright::construction::Kind;
use strandwright::design::{self, Spec};
use strandwright::{fibre, wet};

fn soaked(name: &str) -> (wet::Soaked, strandwright::rope::Geometry) {
    let d = design::design(&Spec::new(Kind::Hawser, fibre::named(name).unwrap(), 0.024).unwrap())
        .unwrap();
    (wet::soak(&d.rope, &d.geometry).unwrap(), d.geometry)
}

#[test]
fn a_wet_manila_rope_draws_up_short() {
    let (s, g) = soaked("manila");
    assert!((0.03..0.15).contains(&s.shrink), "{}", s.shrink);
    assert!((s.diameter / g.diameter - 1.15).abs() < 1e-12);
    assert!(s.lay_angle > 32f64.to_radians());
}

#[test]
fn polyester_does_not_shrink_and_hemp_shrinks_more_than_manila() {
    let (p, _) = soaked("polyester");
    assert!(p.shrink.abs() < 1e-12, "{}", p.shrink);
    let (h, _) = soaked("hemp");
    let (m, _) = soaked("manila");
    assert!(h.shrink > m.shrink);
}

#[test]
fn swell_by_fibre() {
    assert_eq!(wet::swell(fibre::named("cotton").unwrap()), 0.2);
    assert_eq!(wet::swell(fibre::named("hmpe").unwrap()), 0.0);
    assert!(wet::swell(fibre::named("nylon").unwrap()) > 0.0);
}

#[test]
fn the_wet_command() {
    let out = common::ok(&[
        "wet", "--fibre", "manila", "--size", "24 mm", "--length", "20 m",
    ]);
    assert!(out.contains("draws up"), "{out}");
    assert!(out.contains("swells to"), "{out}");
    let out = common::ok(&[
        "wet",
        "--fibre",
        "polyester",
        "--size",
        "24 mm",
        "--length",
        "20 m",
    ]);
    assert!(out.contains("no change"), "{out}");
}
