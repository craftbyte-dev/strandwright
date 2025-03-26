use std::f64::consts::PI;

use strandwright::fibre;
use strandwright::splice::{self, Kind};

#[test]
fn tucks_by_fibre() {
    assert_eq!(splice::tucks(fibre::named("manila").unwrap()), 3);
    assert_eq!(splice::tucks(fibre::named("nylon").unwrap()), 5);
    assert_eq!(splice::tucks(fibre::named("dyneema").unwrap()), 6);
}

#[test]
fn an_eye_splice_in_manila() {
    let m = fibre::named("manila").unwrap();
    let s = splice::splice(Kind::Eye, m, 0.024, 0.066, Some(0.3)).unwrap();
    assert_eq!(s.tucks, 3);
    // three tucks of four diameters and two to finish: fourteen diameters of strand
    assert!((s.unlay - 14.0 * 0.024).abs() < 1e-12);
    assert!((s.length - 4.5 * 0.024).abs() < 1e-12);
    let round = 0.6 + PI * 0.024;
    assert!((s.consumed - (round + s.unlay)).abs() < 1e-12);
    assert_eq!(s.eye, Some(0.3));
}

#[test]
fn synthetics_take_longer_splices() {
    let m = splice::splice(
        Kind::Short,
        fibre::named("hemp").unwrap(),
        0.02,
        0.055,
        None,
    )
    .unwrap();
    let p = splice::splice(
        Kind::Short,
        fibre::named("polyester").unwrap(),
        0.02,
        0.055,
        None,
    )
    .unwrap();
    assert!(p.unlay > m.unlay && p.length > m.length);
    assert!((p.consumed - 2.0 * p.unlay).abs() < 1e-12);
}

#[test]
fn a_long_splice_goes_by_the_lay() {
    let s = splice::splice(
        Kind::Long,
        fibre::named("manila").unwrap(),
        0.024,
        0.066,
        None,
    )
    .unwrap();
    assert!((s.length - 12.0 * 0.066).abs() < 1e-12);
    assert!((s.unlay - (6.0 * 0.066 + 2.0 * 0.024)).abs() < 1e-12);
    assert!(s.length > 0.5);
}

#[test]
fn a_back_splice_and_a_missing_eye() {
    let m = fibre::named("sisal").unwrap();
    let b = splice::splice(Kind::Back, m, 0.012, 0.033, None).unwrap();
    assert!(b.eye.is_none());
    assert!(b.consumed > b.unlay);
    assert!(splice::splice(Kind::Eye, m, 0.012, 0.033, None).is_err());
    assert!(splice::splice(Kind::Eye, m, 0.012, 0.033, Some(0.0)).is_err());
    assert!(splice::splice(Kind::Eye, m, 0.0, 0.033, Some(0.1)).is_err());
}

#[test]
fn an_eye_round_a_thimble() {
    let e = splice::eye_for_pin(0.05, 0.016).unwrap();
    assert!((e - PI * 0.066 / 2.0).abs() < 1e-12);
    assert!(splice::eye_for_pin(0.0, 0.016).is_err());
}

#[test]
fn cut_length_adds_what_the_ends_use() {
    let m = fibre::named("manila").unwrap();
    let eye = splice::splice(Kind::Eye, m, 0.024, 0.066, Some(0.3)).unwrap();
    let back = splice::splice(Kind::Back, m, 0.024, 0.066, None).unwrap();
    let cut = splice::cut_length(10.0, &[&eye, &back]).unwrap();
    assert!((cut - (10.0 + eye.consumed - 0.3 + back.consumed)).abs() < 1e-12);
    assert_eq!(splice::cut_length(10.0, &[]).unwrap(), 10.0);
    assert!(splice::cut_length(0.0, &[]).is_err());
}

#[test]
fn splices_read_by_name() {
    assert_eq!(Kind::parse("Long Splice").unwrap(), Kind::Long);
    assert_eq!(Kind::parse("crown").unwrap(), Kind::Back);
    assert!(Kind::parse("weave").is_err());
    assert_eq!(Kind::Short.name(), "short splice");
}
