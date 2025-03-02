use strandwright::construction::{Construction, Kind};
use strandwright::fibre;
use strandwright::form;
use strandwright::rope::{Angles, Rope};

fn rope(kind: Kind, strand: f64, lay: f64) -> Rope {
    Rope::new(
        Construction::usual(kind),
        fibre::named("manila").unwrap(),
        3600.0,
        30,
        Angles::degrees(15.0, strand, lay, 28.0),
    )
    .unwrap()
}

#[test]
fn a_hawser_unlays_under_load() {
    let f = form::torque_factor(&rope(Kind::Hawser, 30.0, 32.0)).unwrap();
    assert!((0.07..0.14).contains(&f), "{f}");
    assert_eq!(
        form::behaviour(f),
        "unlays under load; hold or seize both ends"
    );
}

#[test]
fn harder_strands_cut_the_torque() {
    let soft = form::torque_factor(&rope(Kind::Hawser, 20.0, 32.0)).unwrap();
    let hard = form::torque_factor(&rope(Kind::Hawser, 45.0, 32.0)).unwrap();
    assert!(hard < soft);
}

#[test]
fn torque_grows_with_tension() {
    let r = rope(Kind::Hawser, 30.0, 32.0);
    let t1 = form::torque(&r, 1000.0).unwrap();
    let t2 = form::torque(&r, 2000.0).unwrap();
    assert!((t2 / t1 - 2.0).abs() < 1e-12);
    let d = r.geometry().unwrap().diameter;
    assert!((t1 - form::torque_factor(&r).unwrap() * 1000.0 * d).abs() < 1e-12);
}

#[test]
fn the_balanced_strand_angle_zeroes_the_torque() {
    let r = rope(Kind::Hawser, 30.0, 25.0);
    match form::balanced_strand_angle(&r).unwrap() {
        Some(a) => {
            let mut b = r.clone();
            b.angles.strand = a;
            assert!(form::torque_factor(&b).unwrap().abs() < 1e-9);
            assert!(a > r.angles.lay, "the strands must be harder than the lay");
        }
        None => panic!("a soft laid hawser can be balanced"),
    }
}

#[test]
fn a_hard_lay_cannot_be_balanced_inside_sixty_degrees() {
    let r = rope(Kind::Hawser, 30.0, 45.0);
    assert_eq!(form::balanced_strand_angle(&r).unwrap(), None);
}

#[test]
fn a_cable_turns_against_its_hawsers() {
    let cable = form::torque_factor(&rope(Kind::Cable, 30.0, 32.0)).unwrap();
    let hawser = form::torque_factor(&rope(Kind::Hawser, 30.0, 32.0)).unwrap();
    assert!(cable.abs() < hawser.abs(), "{cable} against {hawser}");
}

#[test]
fn outer_yarns_and_their_look() {
    let r = rope(Kind::Hawser, 30.0, 32.0);
    assert!((form::surface_yarn_degrees(&r) + 2.0).abs() < 1e-9);
    assert!(form::looks(-2.0).starts_with("well formed"));
    assert!(form::looks(10.0).contains("kink"));
    assert!(form::looks(-10.0).contains("proud"));
}

#[test]
fn behaviour_bands() {
    assert_eq!(form::behaviour(0.01), "steady under load");
    assert_eq!(form::behaviour(-0.05), "turns slowly under load");
}

#[test]
fn spin_needs_a_stiffness() {
    let r = rope(Kind::Hawser, 30.0, 32.0);
    let s = form::spin(&r, 5000.0, 10.0).unwrap();
    assert!(s > 0.0);
    assert!(form::spin(&r, 5000.0, 0.0).is_err());
}
