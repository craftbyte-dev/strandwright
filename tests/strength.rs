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

use strandwright::strength::{Condition, Exposure};

#[test]
fn a_new_dry_rope_keeps_all_its_strength() {
    let (f, steps) =
        strength::condition_factor(fibre::named("manila").unwrap(), &Condition::default()).unwrap();
    assert_eq!(f, 1.0);
    assert!(steps.is_empty());
}

#[test]
fn wet_and_tarred_hemp() {
    let hemp = fibre::named("hemp").unwrap();
    let c = Condition {
        wet: true,
        tarred: true,
        ..Condition::default()
    };
    let (f, steps) = strength::condition_factor(hemp, &c).unwrap();
    assert!((f - 1.1 * 0.8).abs() < 1e-12);
    assert_eq!(steps.len(), 2);
}

#[test]
fn tar_is_for_natural_fibre() {
    let c = Condition {
        tarred: true,
        ..Condition::default()
    };
    assert!(strength::condition_factor(fibre::named("nylon").unwrap(), &c).is_err());
}

#[test]
fn rope_left_outdoors_weakens_by_its_worst_grade() {
    let pp = fibre::named("polypropylene").unwrap();
    let c = Condition {
        years: 2.0,
        exposure: Exposure::Outdoors,
        ..Condition::default()
    };
    let (f, _) = strength::condition_factor(pp, &c).unwrap();
    // poor in sunlight: a quarter a year
    assert!((f - 0.75f64.powi(2)).abs() < 1e-12);
    let polyester = fibre::named("polyester").unwrap();
    let (g, _) = strength::condition_factor(polyester, &c).unwrap();
    assert!(g > f);
}

#[test]
fn tar_slows_rot_outdoors() {
    let hemp = fibre::named("hemp").unwrap();
    let bare = Condition {
        years: 5.0,
        exposure: Exposure::Outdoors,
        ..Condition::default()
    };
    let tarred = Condition {
        tarred: true,
        ..bare
    };
    let (b, _) = strength::condition_factor(hemp, &bare).unwrap();
    let (t, _) = strength::condition_factor(hemp, &tarred).unwrap();
    assert!(t > b, "tarred {t} bare {b}");
}

#[test]
fn stored_rope_ages_slowly() {
    let c = Condition {
        years: 10.0,
        ..Condition::default()
    };
    let (f, steps) = strength::condition_factor(fibre::named("cotton").unwrap(), &c).unwrap();
    assert!((f - 0.99f64.powi(10)).abs() < 1e-12);
    assert!(
        steps[0].0.contains("10.0 years stored, 1% a year"),
        "{:?}",
        steps
    );
    let bad = Condition { years: -1.0, ..c };
    assert!(strength::condition_factor(fibre::named("cotton").unwrap(), &bad).is_err());
}

#[test]
fn exposures_read() {
    assert_eq!(Exposure::parse("Outside").unwrap(), Exposure::Outdoors);
    assert_eq!(Exposure::parse("shed").unwrap(), Exposure::Sheltered);
    assert_eq!(Exposure::parse("dry").unwrap(), Exposure::Stored);
    assert!(Exposure::parse("underwater").is_err());
    assert_eq!(Exposure::Sheltered.name(), "sheltered");
}

#[test]
fn a_fibre_without_a_guide_figure_is_refused() {
    let mut f = fibre::named("hemp").unwrap().clone();
    f.guide = 0.0;
    let leaked: &'static strandwright::fibre::Fibre = Box::leak(Box::new(f));
    assert!(strength::guide_constant(leaked).is_err());
    assert!(strength::guide(leaked, Kind::Hawser, 0.02).is_err());
    let catalogue: Vec<f64> = fibre::all().map(|f| f.guide).collect();
    assert!(catalogue.iter().all(|&g| g > 0.0));
}
