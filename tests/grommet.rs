mod common;

use strandwright::construction::Kind;
use strandwright::design::{self, Spec};
use strandwright::fibre;
use strandwright::grommet;

fn geometry(kind: Kind, mm: f64) -> strandwright::rope::Geometry {
    let s = Spec::new(kind, fibre::named("manila").unwrap(), mm / 1e3).unwrap();
    design::design(&s).unwrap().geometry
}

#[test]
fn a_grommet_takes_three_turns_and_two_tails() {
    let g = geometry(Kind::Hawser, 16.0);
    let r = grommet::grommet(&g, 0.2).unwrap();
    assert!((r.round - std::f64::consts::PI * (0.2 + g.diameter)).abs() < 1e-12);
    let expect = 3.0 * r.round * g.lay_take_up + 12.0 * g.diameter;
    assert!((r.strand - expect).abs() < 1e-12);
    assert!((r.rope - r.strand / g.lay_take_up).abs() < 1e-12);
    assert!(r.rope > 3.0 * r.round);
    assert!((r.breaking_force(10_000.0) - 17_000.0).abs() < 1e-9);
}

#[test]
fn small_rings_and_cables_are_refused() {
    let g = geometry(Kind::Hawser, 16.0);
    assert!(grommet::grommet(&g, 0.03).is_err());
    assert!(grommet::grommet(&g, 0.0).is_err());
    let c = geometry(Kind::Cable, 48.0);
    assert!(grommet::grommet(&c, 0.5).is_err());
}

#[test]
fn the_grommet_command() {
    let out = common::ok(&[
        "grommet", "--fibre", "manila", "--size", "16 mm", "--inside", "200 mm",
    ]);
    assert!(out.contains("strand:"), "{out}");
    assert!(out.contains("cut:"), "{out}");
    assert!(out.contains("breaks at:"), "{out}");
    assert_eq!(
        common::run(&["grommet", "--fibre", "manila", "--size", "16 mm", "--inside", "20 mm"]).0,
        2
    );
}
