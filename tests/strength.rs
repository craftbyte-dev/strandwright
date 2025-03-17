use strandwright::construction::{Construction, Kind};
use strandwright::design::{self, Spec};
use strandwright::fibre;
use strandwright::rope::{Angles, Rope};
use strandwright::strength;

fn designed(name: &str, mm: f64, kind: Kind) -> Rope {
    let s = Spec::new(kind, fibre::named(name).unwrap(), mm / 1e3).unwrap();
    design::design(&s).unwrap().rope
}

#[test]
fn the_built_up_strength_is_the_product_of_its_steps() {
    let r = designed("manila", 24.0, Kind::Hawser);
    let s = strength::breaking_force(&r).unwrap();
    let all = s.yarn * s.yarns as f64;
    assert!((s.force - all * s.efficiency()).abs() < 1e-6);
    assert_eq!(s.yarns, 3 * r.yarns);
    assert_eq!(s.cable, 1.0);
    assert!((s.lay - 32f64.to_radians().cos().powi(2)).abs() < 1e-12);
}

#[test]
fn built_up_strengths_land_near_the_guide_figures() {
    for name in [
        "manila",
        "sisal",
        "hemp",
        "nylon",
        "polyester",
        "polypropylene",
    ] {
        let r = designed(name, 24.0, Kind::Hawser);
        let built = strength::breaking_force(&r).unwrap().force;
        let guide = strength::guide(r.fibre, Kind::Hawser, 0.024).unwrap();
        let ratio = built / guide;
        assert!(
            (0.75..1.35).contains(&ratio),
            "{name}: built {built} guide {guide}"
        );
    }
}

#[test]
fn realisation_falls_slowly_with_size() {
    assert_eq!(strength::realisation(0.006), 0.9);
    assert!((strength::realisation(0.020) - 0.85).abs() < 1e-12);
    assert!((strength::realisation(0.040) - 0.80).abs() < 1e-12);
    assert_eq!(strength::realisation(2.0), 0.6);
}

#[test]
fn harder_lay_is_weaker() {
    let soft = Rope::new(
        Construction::usual(Kind::Hawser),
        fibre::named("manila").unwrap(),
        3600.0,
        28,
        Angles::degrees(13.0, 26.0, 28.0, 28.0),
    )
    .unwrap();
    let mut hard = soft.clone();
    hard.angles = Angles::degrees(13.0, 35.0, 37.0, 28.0);
    let s = strength::breaking_force(&soft).unwrap();
    let h = strength::breaking_force(&hard).unwrap();
    assert!(h.force < s.force);
}

#[test]
fn a_cable_keeps_less_of_its_yarns() {
    let c = strength::breaking_force(&designed("manila", 60.0, Kind::Cable)).unwrap();
    let h = strength::breaking_force(&designed("manila", 60.0, Kind::Hawser)).unwrap();
    assert!(c.cable < 1.0);
    assert!(c.efficiency() < h.efficiency());
}

#[test]
fn guide_figures_scale_with_the_square() {
    let m = fibre::named("manila").unwrap();
    let a = strength::guide(m, Kind::Hawser, 0.012).unwrap();
    let b = strength::guide(m, Kind::Hawser, 0.024).unwrap();
    assert!((b / a - 4.0).abs() < 1e-12);
    assert!((a - 62.5 * 144.0).abs() < 1e-9);
    let shroud = strength::guide(m, Kind::Shroud, 0.024).unwrap();
    assert!((shroud / b - 0.9).abs() < 1e-12);
    assert!(strength::guide(m, Kind::Hawser, 0.0).is_err());
    for f in fibre::all() {
        assert!(strength::guide_constant(f).is_ok(), "{}", f.name);
    }
}

#[test]
fn the_old_girth_rule() {
    let m = fibre::named("manila").unwrap();
    // a 3 inch manila: three long tons
    let f = strength::old_rule(m, 3.0).unwrap();
    assert!((f - 3.0 * 9964.016).abs() < 1.0, "{f}");
    let h = strength::old_rule(fibre::named("hemp").unwrap(), 3.0).unwrap();
    assert!(h < f);
    assert!(strength::old_rule(fibre::named("nylon").unwrap(), 3.0).is_err());
    assert!(strength::old_rule(m, 0.0).is_err());
}
