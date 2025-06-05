use strandwright::construction::Kind;
use strandwright::design::{self, Hardness, Spec};
use strandwright::fibre;

fn spec(kind: Kind, name: &str, mm: f64) -> Spec {
    Spec::new(kind, fibre::named(name).unwrap(), mm / 1e3).unwrap()
}

#[test]
fn hardness_reads_and_orders_its_angles() {
    assert_eq!(Hardness::parse("plain").unwrap(), Hardness::Medium);
    assert_eq!(Hardness::parse("Hard Laid").unwrap(), Hardness::Hard);
    assert!(Hardness::parse("crunchy").is_err());
    let lays: Vec<f64> = Hardness::ALL.iter().map(|h| h.lay_degrees()).collect();
    assert!(lays.windows(2).all(|w| w[0] < w[1]));
    for h in Hardness::ALL {
        assert!(h.strand_degrees() < h.lay_degrees());
        assert_eq!(Hardness::parse(h.name()).unwrap(), h);
        assert!(!h.note().is_empty());
    }
}

#[test]
fn usual_yarn_counts_by_size() {
    assert_eq!(design::usual_yarn_tex(0.024), 3600.0);
    assert_eq!(design::usual_yarn_tex(0.002), 600.0);
    assert_eq!(design::usual_yarn_tex(0.2), 8000.0);
}

#[test]
fn staple_yarns_are_spun_to_their_best_angle() {
    let manila = design::usual_yarn_angle(fibre::named("manila").unwrap(), 3600.0).unwrap();
    assert!(
        (8.0..20.0).contains(&manila.to_degrees()),
        "{}",
        manila.to_degrees()
    );
    let nylon = design::usual_yarn_angle(fibre::named("nylon").unwrap(), 3600.0).unwrap();
    assert!((nylon.to_degrees() - 8.0).abs() < 1e-12);
}

#[test]
fn a_design_comes_within_a_yarn_of_the_order() {
    for mm in [8.0, 12.0, 24.0, 40.0, 64.0] {
        let d = design::design(&spec(Kind::Hawser, "manila", mm)).unwrap();
        // one yarn in n moves the size by about one in 2n
        let allowed = 0.6 / d.rope.yarns as f64 + 1e-9;
        assert!(
            d.error().abs() <= allowed,
            "{mm} mm: {} with {} yarns",
            d.error(),
            d.rope.yarns
        );
    }
}

#[test]
fn a_bigger_rope_needs_more_yarns() {
    let small = design::design(&spec(Kind::Hawser, "hemp", 16.0)).unwrap();
    let big = design::design(&spec(Kind::Hawser, "hemp", 32.0)).unwrap();
    assert!(big.rope.yarns > small.rope.yarns);
    assert!(big.rope.yarn_tex > small.rope.yarn_tex);
}

#[test]
fn exact_yarns_go_as_the_square_of_the_size() {
    let mut s = spec(Kind::Hawser, "sisal", 20.0);
    s.yarn_tex = Some(3000.0);
    let a = design::yarns_exact(&s).unwrap();
    s.diameter = 0.040;
    let b = design::yarns_exact(&s).unwrap();
    assert!((b / a - 4.0).abs() < 1e-9);
}

#[test]
fn harder_lay_needs_more_yarn_for_the_same_size() {
    let mut s = spec(Kind::Hawser, "manila", 24.0);
    s.yarn_tex = Some(3600.0);
    s.hardness = Hardness::Soft;
    let soft = design::design(&s).unwrap();
    s.hardness = Hardness::Hard;
    let hard = design::design(&s).unwrap();
    assert!(hard.geometry.mass > soft.geometry.mass * 0.98);
    assert!(hard.geometry.lay_ratio() < soft.geometry.lay_ratio());
}

#[test]
fn a_drilled_plate_sets_the_yarn_count() {
    let s = spec(Kind::Hawser, "manila", 24.0);
    let tex = design::yarn_tex_for(&s, 30).unwrap();
    let mut fixed = s.clone();
    fixed.yarn_tex = Some(tex);
    let exact = design::yarns_exact(&fixed).unwrap();
    assert!((exact - 30.0).abs() < 0.05, "{exact}");
    assert!(design::yarn_tex_for(&s, 0).is_err());
}

#[test]
fn shroud_and_cable_designs() {
    let shroud = design::design(&spec(Kind::Shroud, "manila", 24.0)).unwrap();
    assert!(shroud.geometry.heart.is_some());
    assert!(shroud.error().abs() < 0.05);
    let cable = design::design(&spec(Kind::Cable, "manila", 48.0)).unwrap();
    assert!(cable.geometry.cable.is_some());
    assert!(cable.error().abs() < 0.05);
}

#[test]
fn sizes_out_of_reach_are_refused() {
    let f = fibre::named("manila").unwrap();
    assert!(Spec::new(Kind::Hawser, f, 0.0).is_err());
    assert!(Spec::new(Kind::Hawser, f, 0.3).is_err());
    let mut s = Spec::new(Kind::Hawser, f, 0.02).unwrap();
    s.yarn_tex = Some(-5.0);
    assert!(design::design(&s).is_err());
}

#[test]
fn angles_can_be_set_in_place_of_the_hardness() {
    let mut s = spec(Kind::Hawser, "manila", 24.0);
    s.lay_angle = Some(35f64.to_radians());
    let d = design::design(&s).unwrap();
    assert!((d.rope.angles.lay.to_degrees() - 35.0).abs() < 1e-12);
    // the strand keeps the hardness's step below the lay
    assert!((d.rope.angles.strand.to_degrees() - 33.0).abs() < 1e-9);
    s.strand_angle = Some(40f64.to_radians());
    let d = design::design(&s).unwrap();
    assert!((d.rope.angles.strand.to_degrees() - 40.0).abs() < 1e-9);
    s.lay_angle = Some(70f64.to_radians());
    assert!(design::design(&s).is_err());
}
