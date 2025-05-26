mod common;

use strandwright::construction::Kind;
use strandwright::design::{self, Spec};
use strandwright::fibre;
use strandwright::top;

fn geometry() -> strandwright::rope::Geometry {
    design::design(&Spec::new(Kind::Hawser, fibre::named("manila").unwrap(), 0.024).unwrap())
        .unwrap()
        .geometry
}

#[test]
fn the_top_fits_its_strands() {
    let g = geometry();
    let r = top::rig(&g, 36_000.0).unwrap();
    assert!((r.groove - 1.15 * g.strand_diameter).abs() < 1e-12);
    assert!(
        r.top > g.diameter && r.top < 1.5 * g.diameter,
        "{} {}",
        r.top,
        g.diameter
    );
    assert!((r.length - 2.5 * r.top).abs() < 1e-12);
}

#[test]
fn the_sledge_drags_a_fiftieth_of_the_strength() {
    let g = geometry();
    let r = top::rig(&g, 36_000.0).unwrap();
    assert!((r.tension - 720.0).abs() < 1e-9);
    assert!((r.sledge - 720.0 / (0.4 * 9.80665)).abs() < 1e-9);
    assert!(top::rig(&g, 0.0).is_err());
}

#[test]
fn the_top_runs_a_lay_for_each_turn() {
    let g = geometry();
    assert!((top::top_pace(&g, 30.0).unwrap() - 30.0 * g.lay_length).abs() < 1e-12);
    assert!(top::groove_speed(&g, 30.0).unwrap() > top::top_pace(&g, 30.0).unwrap());
    assert!(top::top_pace(&g, 0.0).is_err());
}

#[test]
fn the_top_command() {
    let out = common::ok(&["top", "--fibre", "manila", "--size", "24 mm"]);
    for label in ["grooves:", "top:", "sledge:", "runs:"] {
        assert!(out.contains(label), "{label}: {out}");
    }
    assert_eq!(
        common::run(&["top", "--fibre", "manila", "--size", "24 mm", "--laying", "0 rpm"]).0,
        2
    );
}
