use strandwright::construction::{Construction, Kind};
use strandwright::fibre;
use strandwright::rope::{Angles, Rope};
use strandwright::units::FATHOM;
use strandwright::walk::{self, Walk};

fn rope(kind: Kind, name: &str) -> Rope {
    Rope::new(
        Construction::usual(kind),
        fibre::named(name).unwrap(),
        3600.0,
        28,
        Angles::degrees(13.0, 30.0, 32.0, 28.0),
    )
    .unwrap()
}

#[test]
fn a_thousand_foot_walk_makes_about_a_coil() {
    let g = rope(Kind::Hawser, "hemp").geometry().unwrap();
    let w = Walk::new(1000.0 * 0.3048).unwrap();
    let made = walk::rope_from_walk(&w, &g) / FATHOM;
    assert!((115.0..135.0).contains(&made), "{made} fathoms");
}

#[test]
fn contraction_is_the_two_take_ups() {
    let g = rope(Kind::Hawser, "manila").geometry().unwrap();
    assert!((walk::contraction(&g) - g.strand_take_up * g.lay_take_up).abs() < 1e-12);
    let c = rope(Kind::Cable, "manila").geometry().unwrap();
    let cable = c.cable.unwrap().take_up;
    assert!((walk::contraction(&c) - c.strand_take_up * c.lay_take_up * cable).abs() < 1e-12);
}

#[test]
fn walk_and_rope_lengths_round_trip() {
    let g = rope(Kind::Hawser, "manila").geometry().unwrap();
    let need = walk::walk_for_rope(220.0, 2.0, &g).unwrap();
    let w = Walk::with_waste(need, 2.0).unwrap();
    assert!((walk::rope_from_walk(&w, &g) - 220.0).abs() < 1e-9);
    assert!(walk::walk_for_rope(0.0, 2.0, &g).is_err());
    assert!(walk::walk_for_rope(10.0, -1.0, &g).is_err());
}

#[test]
fn bad_walks_are_refused() {
    assert!(Walk::new(0.0).is_err());
    assert!(Walk::with_waste(10.0, 5.0).is_err());
    assert!(Walk::with_waste(10.0, -1.0).is_err());
    assert_eq!(Walk::new(300.0).unwrap().end_waste, FATHOM);
}

#[test]
fn a_bill_adds_up() {
    let r = rope(Kind::Hawser, "manila");
    let b = walk::bill(&r, 220.0, FATHOM).unwrap();
    assert_eq!(b.yarns, 84);
    assert!((b.yarn_length - 84.0 * b.walk).abs() < 1e-9);
    assert!((b.yarn_mass - b.yarn_length * 3600.0e-6).abs() < 1e-9);
    assert!((b.fibre_mass - b.yarn_mass / 0.9).abs() < 1e-9);
    assert!(b.rope_mass < b.yarn_mass);
    assert!(
        (0.95..1.0).contains(&b.yield_share()),
        "{}",
        b.yield_share()
    );
}

#[test]
fn a_cable_draws_out_three_hawsers_of_yarn() {
    let r = rope(Kind::Cable, "manila");
    let b = walk::bill(&r, 100.0, 0.0).unwrap();
    assert_eq!(b.yarns, 3 * 3 * 28);
    // with no waste at the ends, every gram of yarn is in the rope
    assert!((b.yield_share() - 1.0).abs() < 1e-9);
}

#[test]
fn filament_wastes_less_in_spinning() {
    assert_eq!(walk::spinning_waste(&rope(Kind::Hawser, "polyester")), 0.02);
    assert_eq!(walk::spinning_waste(&rope(Kind::Hawser, "sisal")), 0.10);
}

#[test]
fn a_walk_longer_than_any_ever_built_is_refused() {
    assert!(Walk::new(1e11).is_err());
    assert!(Walk::new(2500.0).is_err());
    assert!(Walk::new(400.0).is_ok());
}
