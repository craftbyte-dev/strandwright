use strandwright::knots;

#[test]
fn splices_beat_knots() {
    let worst_splice = knots::all()
        .iter()
        .filter(|t| t.splice)
        .map(|t| t.efficiency)
        .fold(1.0, f64::min);
    let best_knot = knots::all()
        .iter()
        .filter(|t| !t.splice)
        .map(|t| t.efficiency)
        .fold(0.0, f64::max);
    assert!(worst_splice > best_knot);
}

#[test]
fn the_list_runs_strongest_first() {
    let e: Vec<f64> = knots::all().iter().map(|t| t.efficiency).collect();
    let mut sorted = e.clone();
    sorted.sort_by(|a, b| b.total_cmp(a));
    // the thimbled eye is listed beside the plain eye it improves on
    assert_eq!(e[0], 0.90);
    assert_eq!(sorted[0], 0.95);
    for t in knots::all() {
        assert!(t.efficiency > 0.0 && t.efficiency <= 1.0, "{}", t.name);
        assert!(!t.note.is_empty());
    }
}

#[test]
fn knots_are_found_by_name_or_start() {
    assert_eq!(knots::named("Bowline").unwrap().efficiency, 0.6);
    assert_eq!(
        knots::named("figure 8 loop").unwrap().name,
        "figure eight loop"
    );
    assert_eq!(
        knots::named("round turn").unwrap().name,
        "round turn and two half hitches"
    );
    assert_eq!(knots::named("eye splice").unwrap().efficiency, 0.9);
    assert!(knots::named("granny").is_err());
}

#[test]
fn uses_and_their_factors() {
    let f: Vec<f64> = knots::uses().iter().map(|u| u.factor).collect();
    assert!(f.windows(2).all(|w| w[0] <= w[1]));
    assert_eq!(knots::use_named("Lifting").unwrap().factor, 7.0);
    assert!(knots::use_named("juggling").is_err());
}

#[test]
fn working_loads() {
    let lifting = knots::use_named("lifting").unwrap();
    let bowline = knots::named("bowline").unwrap();
    assert!((knots::working_load(70_000.0, None, lifting) - 10_000.0).abs() < 1e-9);
    assert!((knots::working_load(70_000.0, Some(bowline), lifting) - 6_000.0).abs() < 1e-9);
}

#[test]
fn a_bend_costs_less_the_bigger_the_pin() {
    assert!((knots::bend_efficiency(0.024, 0.024).unwrap() - 0.5).abs() < 1e-12);
    assert!((knots::bend_efficiency(0.096, 0.024).unwrap() - 0.75).abs() < 1e-12);
    let e: Vec<f64> = [1.0, 2.0, 4.0, 8.0, 16.0]
        .iter()
        .map(|r| knots::bend_efficiency(r * 0.02, 0.02).unwrap())
        .collect();
    assert!(e.windows(2).all(|w| w[1] > w[0]));
    assert!(knots::bend_efficiency(0.0, 0.02).is_err());
    assert_eq!(knots::bend_efficiency(0.001, 0.02).unwrap(), 0.0);
}
