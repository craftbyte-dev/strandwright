use std::f64::consts::{PI, TAU};

use strandwright::helix::{self, Helix};

#[test]
fn angle_and_lay_round_trip() {
    let h = Helix::from_angle(0.01, 30f64.to_radians()).unwrap();
    assert!((h.angle().to_degrees() - 30.0).abs() < 1e-12);
    assert!((h.lay - TAU * 0.01 / 30f64.to_radians().tan()).abs() < 1e-15);
}

#[test]
fn a_turn_is_the_hypotenuse_of_lay_and_circumference() {
    // radius chosen so the circumference is 3 and the lay 4
    let h = Helix::new(3.0 / TAU, 4.0).unwrap();
    assert!((h.turn_length() - 5.0).abs() < 1e-12);
    assert!((h.take_up() - 1.25).abs() < 1e-12);
    assert!((h.turns_per_metre() - 0.25).abs() < 1e-12);
}

#[test]
fn a_straight_line_has_no_curvature() {
    let h = Helix::new(0.0, 1.0).unwrap();
    assert_eq!(h.angle(), 0.0);
    assert_eq!(h.curvature(), 0.0);
    assert_eq!(h.torsion(), 0.0);
    assert_eq!(h.take_up(), 1.0);
}

#[test]
fn curvature_and_torsion_of_a_helix() {
    let h = Helix::from_angle(0.02, PI / 4.0).unwrap();
    assert!((h.curvature() - 0.5 / 0.02).abs() < 1e-9);
    assert!((h.torsion() - 0.5 / 0.02).abs() < 1e-9);
}

#[test]
fn deeper_radii_lie_flatter() {
    let h = Helix::from_angle(0.01, 35f64.to_radians()).unwrap();
    assert!(h.angle_at(0.005) < h.angle());
    assert_eq!(h.angle_at(0.0), 0.0);
    assert!((h.angle_at(0.01) - h.angle()).abs() < 1e-15);
}

#[test]
fn bad_helices_are_refused() {
    assert!(Helix::new(-1.0, 1.0).is_err());
    assert!(Helix::new(1.0, 0.0).is_err());
    assert!(Helix::new(f64::NAN, 1.0).is_err());
    assert!(Helix::from_angle(1.0, 0.0).is_err());
    assert!(Helix::from_angle(1.0, PI / 2.0).is_err());
    assert!(Helix::from_angle(0.0, 0.5).is_err());
}

#[test]
fn flat_contact_radii_match_plane_packing() {
    let d = 1.0;
    // three touching circles sit on a circle of d over root three
    assert!((helix::contact_radius(3, d, 0.0).unwrap() - 1.0 / 3f64.sqrt()).abs() < 1e-12);
    // four sit on d over root two
    assert!((helix::contact_radius(4, d, 0.0).unwrap() - 1.0 / 2f64.sqrt()).abs() < 1e-12);
    // six sit on a circle of d, round a seventh of the same size
    assert!((helix::contact_radius(6, d, 0.0).unwrap() - 1.0).abs() < 1e-12);
}

#[test]
fn a_steeper_lay_pushes_strands_apart() {
    let flat = helix::contact_radius(3, 1.0, 0.0).unwrap();
    let steep = helix::contact_radius(3, 1.0, 35f64.to_radians()).unwrap();
    assert!(
        steep > flat * 1.05 && steep < flat * 1.07,
        "{steep} against {flat}"
    );
}

#[test]
fn contact_radius_refuses_nonsense() {
    assert!(helix::contact_radius(1, 1.0, 0.1).is_err());
    assert!(helix::contact_radius(3, 0.0, 0.1).is_err());
    assert!(helix::contact_radius(3, 1.0, PI / 2.0).is_err());
    assert!(helix::contact_radius(3, 1.0, -0.1).is_err());
}

#[test]
fn contact_for_lay_is_self_consistent() {
    let (angle, r) = helix::contact_for_lay(3, 0.011, 0.08).unwrap();
    assert!((helix::contact_radius(3, 0.011, angle).unwrap() - r).abs() < 1e-12);
    assert!(((TAU * r / 0.08).atan() - angle).abs() < 1e-12);
    assert!(helix::contact_for_lay(3, 0.011, 0.0).is_err());
}
