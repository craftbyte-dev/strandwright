use std::f64::consts::PI;

use strandwright::construction::{Construction, Kind};
use strandwright::fibre;
use strandwright::rope::{Angles, Rope};
use strandwright::yarn::Hand;

fn rope(kind: Kind, name: &str, tex: f64, yarns: usize) -> Rope {
    Rope::new(
        Construction::usual(kind),
        fibre::named(name).unwrap(),
        tex,
        yarns,
        Angles::degrees(15.0, 30.0, 32.0, 30.0),
    )
    .unwrap()
}

#[test]
fn a_manila_hawser_of_thirty_yarns_is_about_an_inch() {
    let g = rope(Kind::Hawser, "manila", 3600.0, 30).geometry().unwrap();
    assert!((g.diameter * 1e3 - 24.9).abs() < 0.2, "{}", g.diameter);
    // about 41 kg a hundred metres, which is what the cordage tables give a 25 mm manila
    assert!((g.mass * 100.0 - 41.2).abs() < 0.3, "{}", g.mass);
    assert!((g.lay_ratio() - 2.75).abs() < 0.05, "{}", g.lay_ratio());
    assert!(g.heart.is_none() && g.cable.is_none());
}

#[test]
fn the_rope_packs_about_half_its_circle_with_fibre() {
    for (name, lo, hi) in [("manila", 0.5, 0.6), ("polyester", 0.6, 0.7)] {
        let r = rope(Kind::Hawser, name, 3600.0, 30);
        let g = r.geometry().unwrap();
        let solid = PI / 4.0 * g.diameter.powi(2) * r.fibre.density;
        let fill = g.mass / solid;
        assert!((lo..hi).contains(&fill), "{name} {fill}");
    }
}

#[test]
fn more_yarns_make_a_thicker_heavier_rope() {
    let a = rope(Kind::Hawser, "hemp", 3000.0, 20).geometry().unwrap();
    let b = rope(Kind::Hawser, "hemp", 3000.0, 40).geometry().unwrap();
    assert!(b.diameter > a.diameter && b.mass > a.mass);
    // twice the yarn is twice the weight, and root two the size
    assert!((b.mass / a.mass - 2.0).abs() < 1e-9);
    assert!((b.diameter / a.diameter - 2f64.sqrt()).abs() < 1e-9);
}

#[test]
fn take_ups_and_twists_follow_the_angles() {
    let r = rope(Kind::Hawser, "manila", 3600.0, 30);
    let g = r.geometry().unwrap();
    assert!((g.lay_take_up - 1.0 / 32f64.to_radians().cos()).abs() < 1e-12);
    let st = (1.0 + 1.0 / 30f64.to_radians().cos()) / 2.0;
    assert!((g.strand_take_up - st).abs() < 1e-12);
    assert!((g.strand_tex - 30.0 * 3600.0 * st).abs() < 1e-6);
    let tan = (PI * g.strand_diameter * g.strand_twist).atan();
    assert!((tan.to_degrees() - 30.0).abs() < 1e-9);
    assert!((r.yarn().surface_angle().to_degrees() - 15.0).abs() < 1e-9);
    assert!((g.girth() - PI * g.diameter).abs() < 1e-15);
}

#[test]
fn yarn_and_strand_lengths_in_a_metre_of_rope() {
    let g = rope(Kind::Hawser, "manila", 3600.0, 30).geometry().unwrap();
    let per = g.yarn_per_metre(3, 30);
    assert!((per - 90.0 * g.strand_take_up * g.lay_take_up).abs() < 1e-9);
    // the yarn in a metre of rope weighs what the metre of rope weighs
    assert!((per * 3600.0 * 1e-6 - g.mass).abs() < 1e-9);
    assert_eq!(g.strand_per_metre(), g.lay_take_up);
}

#[test]
fn a_shroud_rope_has_a_heart() {
    let s = rope(Kind::Shroud, "manila", 3600.0, 22).geometry().unwrap();
    let h = s.heart.unwrap();
    assert!(
        h > 0.2 * s.strand_diameter && h < 0.6 * s.strand_diameter,
        "{h}"
    );
    let strands_only = 4.0 * s.strand_tex * s.lay_take_up * 1e-6;
    assert!(s.mass > strands_only);
}

#[test]
fn a_cable_is_three_hawsers_laid_again() {
    let r = rope(Kind::Cable, "manila", 3600.0, 10);
    let g = r.geometry().unwrap();
    let c = g.cable.unwrap();
    // three round hawsers sit 2.2 of their size across, closed up by a tenth
    let ratio = g.diameter / g.rope_diameter;
    assert!((1.9..2.1).contains(&ratio), "{ratio}");
    assert_eq!(c.diameter, g.diameter);
    assert!((c.take_up - 1.0 / 30f64.to_radians().cos()).abs() < 1e-12);
    let hawser = 3.0 * g.strand_tex * g.lay_take_up * 1e-6;
    assert!((g.mass - 3.0 * hawser * c.take_up).abs() < 1e-12);
    assert!((g.yarn_per_metre(3, 10) * 3600.0 * 1e-6 - g.mass).abs() < 1e-9);
    assert!((g.lay_ratio() - c.lay / g.diameter).abs() < 1e-12);
    assert_eq!(r.yarn().hand, Hand::Z);
}

#[test]
fn bad_ropes_are_refused() {
    let c = Construction::usual(Kind::Hawser);
    let f = fibre::named("sisal").unwrap();
    let ok = Angles::degrees(15.0, 30.0, 32.0, 30.0);
    assert!(Rope::new(c, f, 0.0, 10, ok).is_err());
    assert!(Rope::new(c, f, 100.0, 0, ok).is_err());
    assert!(Rope::new(c, f, 100.0, 5000, ok).is_err());
    assert!(Rope::new(c, f, 100.0, 10, Angles::degrees(0.0, 30.0, 32.0, 30.0)).is_err());
    assert!(Rope::new(c, f, 100.0, 10, Angles::degrees(15.0, 75.0, 32.0, 30.0)).is_err());
    assert!(Rope::new(c, f, 100.0, 10, Angles::degrees(15.0, 30.0, f64::NAN, 30.0)).is_err());
    // a hawser does not care about the cable angle
    assert!(Rope::new(c, f, 100.0, 10, Angles::degrees(15.0, 30.0, 32.0, 0.0)).is_ok());
    let cable = Construction::usual(Kind::Cable);
    assert!(Rope::new(cable, f, 100.0, 10, Angles::degrees(15.0, 30.0, 32.0, 0.0)).is_err());
}
