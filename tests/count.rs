use strandwright::count;

fn find(rows: &[count::Count], unit: &str) -> f64 {
    rows.iter().find(|c| c.unit == unit).unwrap().value
}

#[test]
fn a_count_is_written_every_way() {
    let rows = count::every_way(125.0).unwrap();
    assert_eq!(rows.len(), 9);
    assert!((find(&rows, "tex") - 125.0).abs() < 1e-12);
    assert!((find(&rows, "dtex") - 1250.0).abs() < 1e-9);
    assert!((find(&rows, "den") - 1125.0).abs() < 1e-9);
    assert!((find(&rows, "Nm") - 8.0).abs() < 1e-12);
    assert!((find(&rows, "m/kg") - 8000.0).abs() < 1e-9);
    assert!((find(&rows, "Ne") - 4.724).abs() < 1e-3);
    assert!((find(&rows, "lea") - 13.228).abs() < 1e-3);
    for c in &rows {
        assert!(!c.used_by.is_empty());
    }
}

#[test]
fn every_way_refuses_a_zero_count() {
    assert!(count::every_way(0.0).is_err());
    assert!(count::every_way(f64::NAN).is_err());
}

#[test]
fn lengths_and_masses_of_yarn() {
    // a kilogram of 2000 tex yarn is 500 m
    assert!((count::length_of(1.0, 2000.0).unwrap() - 500.0).abs() < 1e-9);
    assert!((count::mass_of(500.0, 2000.0).unwrap() - 1.0).abs() < 1e-12);
    assert!(count::length_of(1.0, 0.0).is_err());
    assert!(count::mass_of(1.0, -2.0).is_err());
}

#[test]
fn a_skein_gives_its_count() {
    // 100 m of yarn weighing 250 g is 2500 tex
    assert!((count::from_skein(100.0, 0.25).unwrap() - 2500.0).abs() < 1e-9);
    assert!(count::from_skein(0.0, 0.25).is_err());
    assert!(count::from_skein(100.0, 0.0).is_err());
}

#[test]
fn moisture_corrections() {
    assert!((count::commercial(1000.0, 0.12) - 1120.0).abs() < 1e-9);
    // weighed wet at 20 per cent regain, a hemp yarn reads coarse
    let c = count::corrected(1200.0, 0.20, 0.12);
    assert!((c - 1120.0).abs() < 1e-9);
    assert_eq!(count::corrected(500.0, 0.1, 0.1), 500.0);
}

#[test]
fn folded_and_resultant_counts() {
    assert_eq!(count::folded(&[100.0, 100.0, 150.0]), 350.0);
    assert!((count::resultant(&[100.0; 3], 1.05) - 315.0).abs() < 1e-9);
    assert_eq!(count::folded(&[]), 0.0);
}
