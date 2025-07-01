use strandwright::construction::Kind;
use strandwright::design::Hardness;
use strandwright::fibre;
use strandwright::knots;
use strandwright::select::{self, Job};
use strandwright::units::System;

fn job(name: &str, load: f64, use_: &str) -> Job<'static> {
    Job {
        fibre: fibre::named(name).unwrap(),
        kind: Kind::Hawser,
        hardness: Hardness::Medium,
        load,
        end: None,
        use_: knots::use_named(use_).unwrap(),
    }
}

#[test]
fn the_chosen_size_is_the_smallest_that_carries_the_load() {
    let j = job("manila", 5000.0, "lifting");
    let (pick, around) = select::choose(&j, System::Metric).unwrap();
    assert!(pick.working >= 5000.0);
    let i = around
        .iter()
        .position(|c| c.diameter == pick.diameter)
        .unwrap();
    assert!(i == 0 || around[i - 1].working < 5000.0);
    assert!(around.len() <= 3);
}

#[test]
fn a_knot_needs_a_bigger_rope() {
    let plain = select::choose(&job("manila", 5000.0, "lifting"), System::Metric)
        .unwrap()
        .0;
    let mut j = job("manila", 5000.0, "lifting");
    let reef = knots::named("reef knot").unwrap();
    j.end = Some(reef);
    let knotted = select::choose(&j, System::Metric).unwrap().0;
    assert!(knotted.diameter > plain.diameter);
}

#[test]
fn polyester_is_smaller_than_manila_for_the_same_load() {
    let m = select::choose(&job("manila", 8000.0, "static"), System::Metric)
        .unwrap()
        .0;
    let p = select::choose(&job("polyester", 8000.0, "static"), System::Metric)
        .unwrap()
        .0;
    assert!(p.diameter < m.diameter);
}

#[test]
fn imperial_sizes_go_by_the_quarter_inch_of_girth() {
    let sizes = select::stock_sizes(System::Imperial);
    assert_eq!(sizes.len(), 39);
    let girth = sizes[0] * std::f64::consts::PI / 0.0254;
    assert!((girth - 0.5).abs() < 1e-12);
    let (pick, _) = select::choose(&job("hemp", 2000.0, "static"), System::Imperial).unwrap();
    let quarters = pick.diameter * std::f64::consts::PI / 0.0254 * 4.0;
    assert!((quarters - quarters.round()).abs() < 1e-9);
}

#[test]
fn an_impossible_load_is_refused() {
    let e = select::choose(&job("coir", 5e6, "people"), System::Metric).unwrap_err();
    assert!(e.to_string().contains("no stock coir hawser"), "{e}");
    assert!(select::choose(&job("coir", 0.0, "people"), System::Metric).is_err());
}

#[test]
fn candidates_take_the_lower_strength() {
    let j = job("hemp", 1000.0, "static");
    let c = select::candidate(&j, 0.024).unwrap();
    let guide = strandwright::strength::guide(j.fibre, Kind::Hawser, 0.024).unwrap();
    assert!(c.breaking <= guide + 1e-9);
    assert!((c.working - c.breaking / 5.0).abs() < 1e-9);
}

#[test]
fn a_rope_is_sized_from_its_weight() {
    let f = fibre::named("manila").unwrap();
    let d = strandwright::design::design(
        &strandwright::design::Spec::new(Kind::Hawser, f, 0.024).unwrap(),
    )
    .unwrap();
    let found =
        select::size_for_weight(f, Kind::Hawser, Hardness::Medium, d.geometry.mass).unwrap();
    assert!((found - 0.024).abs() < 0.0006, "{found}");
    assert!((select::nearest_stock(found, System::Metric) - 0.024).abs() < 1e-12);
    assert!(select::size_for_weight(f, Kind::Hawser, Hardness::Medium, 1e-6).is_err());
    assert!(select::size_for_weight(f, Kind::Hawser, Hardness::Medium, 500.0).is_err());
    assert!(select::size_for_weight(f, Kind::Hawser, Hardness::Medium, 0.0).is_err());
}

#[test]
fn an_unknown_rope_is_named_by_its_weight() {
    let poly = fibre::named("polyester").unwrap();
    let d = strandwright::design::design(
        &strandwright::design::Spec::new(Kind::Hawser, poly, 0.02).unwrap(),
    )
    .unwrap();
    let list = select::identify(0.02, d.geometry.mass, Kind::Hawser, Some(false)).unwrap();
    // weight alone cannot part fibres whose ropes round to the same yarns: cotton weighs
    // the same as polyester at this size, so polyester is among the exact matches
    let exact: Vec<&str> = list
        .iter()
        .filter(|l| l.off.abs() < 1e-9)
        .map(|l| l.fibre.name)
        .collect();
    assert!(exact.contains(&"polyester"), "{exact:?}");
    assert!(list.windows(2).all(|w| w[0].off.abs() <= w[1].off.abs()));
    assert!(list.iter().all(|l| !l.fibre.floats));
    let floaters = select::identify(0.02, 0.15, Kind::Hawser, Some(true)).unwrap();
    assert!(floaters.iter().all(|l| l.fibre.floats));
    assert!(select::identify(0.02, 0.0, Kind::Hawser, None).is_err());
}
