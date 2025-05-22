mod common;

use std::f64::consts::PI;

use strandwright::serving;

#[test]
fn a_served_length_takes_its_three_coverings() {
    let s = serving::serve(2.0, 0.024, 3, 1.2, 0.05, 0.003).unwrap();
    assert!((s.worming - 3.0 * 2.0 * 1.2).abs() < 1e-12);
    assert!((s.turns - 2.0 / 0.003).abs() < 1e-9);
    let parcel = 2.0 / 0.025 * PI * 0.024;
    assert!((s.parcelling - parcel).abs() < 1e-9);
    assert!(s.marline > s.turns * PI * 0.024);
}

#[test]
fn finer_marline_takes_more_turns() {
    let a = serving::serve(1.0, 0.02, 3, 1.2, 0.05, 0.004).unwrap();
    let b = serving::serve(1.0, 0.02, 3, 1.2, 0.05, 0.002).unwrap();
    assert!(b.turns > a.turns && b.marline > a.marline);
    assert!(serving::serve(0.0, 0.02, 3, 1.2, 0.05, 0.002).is_err());
    assert!(serving::serve(1.0, 0.02, 3, 1.2, 0.0, 0.002).is_err());
}

#[test]
fn a_whipping_is_as_long_as_the_rope_is_wide() {
    let w = serving::whipping(0.024, 0.0015).unwrap();
    let turns = (1.5f64 * 0.024 / 0.0015).ceil();
    assert!((w - (turns * PI * 0.0255 + 0.5)).abs() < 1e-12);
    assert!(serving::whipping(0.024, 0.0).is_err());
}

#[test]
fn the_serve_command() {
    let out = common::ok(&[
        "serve", "--fibre", "hemp", "--size", "24 mm", "--length", "2 m",
    ]);
    for label in ["worming:", "parcelling:", "serving:", "whipping:"] {
        assert!(out.contains(label), "{label}: {out}");
    }
    assert_eq!(
        common::run(&["serve", "--fibre", "hemp", "--size", "24 mm", "--length", "0 m"]).0,
        2
    );
}
