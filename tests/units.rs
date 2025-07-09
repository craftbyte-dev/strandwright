use strandwright::units::{self, Dimension, System, FATHOM, POUND};
use strandwright::Error;

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1.0)
}

#[test]
fn lengths_read_in_every_unit() {
    assert!(close(units::length("24 mm").unwrap(), 0.024, 1e-12));
    assert!(close(units::length("24mm").unwrap(), 0.024, 1e-12));
    assert!(close(units::length("3 in").unwrap(), 0.0762, 1e-12));
    assert!(close(units::length("120 fathom").unwrap(), 219.456, 1e-12));
    assert!(close(
        units::length("1 cable").unwrap(),
        120.0 * FATHOM,
        1e-12
    ));
    assert!(close(units::length("1.2e3 ft").unwrap(), 365.76, 1e-12));
}

#[test]
fn masses_and_forces_read() {
    assert!(close(units::mass("1 cwt").unwrap(), 112.0 * POUND, 1e-12));
    assert!(close(units::mass("2.5t").unwrap(), 2500.0, 1e-12));
    assert!(close(units::force("1 kgf").unwrap(), 9.80665, 1e-12));
    assert!(close(
        units::force("2 Tonne  Force").unwrap(),
        19_613.3,
        1e-9
    ));
    assert!(close(units::force("1 tonf").unwrap(), 9_964.016_418, 1e-9));
    assert!(close(units::force("12.5 kN").unwrap(), 12_500.0, 1e-12));
}

#[test]
fn a_bare_number_is_refused() {
    match units::length("24") {
        Err(Error::Parse { text, .. }) => assert!(text.contains("needs a unit")),
        other => panic!("expected a parse error, got {other:?}"),
    }
}

#[test]
fn unknown_units_and_nonsense_are_refused() {
    assert!(matches!(
        units::length("24 furlongs"),
        Err(Error::Unit { .. })
    ));
    assert!(matches!(units::mass("24 mm"), Err(Error::Unit { .. })));
    assert!(matches!(units::length("mm"), Err(Error::Parse { .. })));
    assert!(matches!(units::length(""), Err(Error::Parse { .. })));
    assert!(matches!(units::length("1e999 m"), Err(Error::Parse { .. })));
}

#[test]
fn huge_quantities_are_refused() {
    assert!(matches!(units::length("2e12 m"), Err(Error::Range(_))));
    assert!(units::length("1e11 m").is_ok());
}

#[test]
fn positive_reader_refuses_zero_and_negative() {
    assert!(units::read_positive(Dimension::Length, "0 m").is_err());
    assert!(units::read_positive(Dimension::Length, "-3 m").is_err());
    assert!(units::read_positive(Dimension::Length, "3 m").is_ok());
}

#[test]
fn split_keeps_exponents_and_signs() {
    assert_eq!(units::split_quantity("-2.5e-3 m"), Some((-2.5e-3, "m")));
    assert_eq!(units::split_quantity("4e"), Some((4.0, "e")));
    assert_eq!(units::split_quantity("+7 kg"), Some((7.0, "kg")));
    assert_eq!(units::split_quantity("abc"), None);
}

#[test]
fn every_unit_lists_with_its_size() {
    for d in Dimension::ALL {
        let listed = units::units_of(d);
        assert_eq!(listed[0].1, 1.0, "{d:?} lists its base unit first");
        assert_eq!(
            listed[0].0.to_ascii_lowercase(),
            d.base().to_ascii_lowercase()
        );
        for (name, size) in listed {
            assert_eq!(units::factor(d, name), Some(size));
        }
    }
}

#[test]
fn fixed_never_prints_negative_zero() {
    assert_eq!(units::fixed(-0.0001, 2), "0.00");
    assert_eq!(units::fixed(-1.5, 1), "-1.5");
    assert_eq!(units::fixed(2.345, 0), "2");
}

#[test]
fn systems_print_in_their_own_units() {
    assert_eq!(System::Metric.show(Dimension::Force, 12_500.0), "12.50 kN");
    assert_eq!(
        System::Imperial.show(Dimension::Length, 219.456),
        "120.0 fathom"
    );
    assert_eq!(
        System::Imperial.show(Dimension::Mass, POUND * 10.0),
        "10.0 lb"
    );
    assert_eq!(System::parse(" Imperial ").unwrap(), System::Imperial);
    assert_eq!(System::parse("si").unwrap(), System::Metric);
    assert!(System::parse("cubits").is_err());
}

#[test]
fn yarn_counts_read_both_ways_round() {
    assert!(close(units::tex("3600 dtex").unwrap(), 360.0, 1e-12));
    assert!(close(units::tex("1.2 ktex").unwrap(), 1200.0, 1e-12));
    assert!(close(units::tex("900 den").unwrap(), 100.0, 1e-12));
    // a metric count is metres to the gram, so Nm 8 is 125 tex
    assert!(close(units::tex("8 Nm").unwrap(), 125.0, 1e-12));
    assert!(close(units::tex("20 Ne").unwrap(), 29.527, 1e-4));
    assert!(close(units::tex("10 lea").unwrap(), 165.35, 1e-4));
    assert!(close(units::tex("300 ft/lb").unwrap(), 4960.55, 1e-5));
    assert!(close(units::tex("500 m/kg").unwrap(), 2000.0, 1e-12));
}

#[test]
fn an_inverse_count_of_zero_is_refused() {
    assert!(matches!(units::tex("0 Nm"), Err(Error::Range(_))));
    assert!(matches!(units::tex("-4 lea"), Err(Error::Range(_))));
    assert!(matches!(units::tex("1e-14 ft/lb"), Err(Error::Range(_))));
}

#[test]
fn inverse_units_turn_both_ways() {
    let d = Dimension::LinearDensity;
    assert!(units::is_inverse(d, "Nm"));
    assert!(!units::is_inverse(d, "dtex"));
    assert!(close(units::to_base(d, 8.0, "Nm").unwrap(), 125.0, 1e-12));
    assert!(close(units::from_base(d, 125.0, "Nm").unwrap(), 8.0, 1e-12));
    assert!(close(
        units::from_base(d, 125.0, "dtex").unwrap(),
        1250.0,
        1e-12
    ));
    assert_eq!(units::to_base(d, 1.0, "furlong"), None);
}

#[test]
fn twist_and_tenacity_read() {
    assert!(close(units::twist("1 tpi").unwrap(), 39.370_08, 1e-6));
    assert!(close(units::twist("2.5 tpcm").unwrap(), 250.0, 1e-12));
    assert!(close(units::tenacity("50 cN/tex").unwrap(), 0.5, 1e-12));
    assert!(close(units::tenacity("9 gpd").unwrap(), 0.794_339, 1e-5));
    assert!(close(units::tenacity("30 rkm").unwrap(), 0.294_2, 1e-4));
}

#[test]
fn times_speeds_and_energy_read() {
    assert!(close(units::time("1.5 h").unwrap(), 5400.0, 1e-12));
    assert!(close(
        units::read(Dimension::Speed, "30 m/min").unwrap(),
        0.5,
        1e-12
    ));
    assert!(close(
        units::read(Dimension::Rotation, "2 rps").unwrap(),
        120.0,
        1e-12
    ));
    assert!(close(
        units::read(Dimension::Energy, "1 kgf m").unwrap(),
        9.80665,
        1e-12
    ));
}

#[test]
fn rope_sizes_read_by_diameter_or_girth() {
    assert!(close(units::size("24 mm").unwrap(), 0.024, 1e-12));
    assert!(close(units::size("24 mm dia").unwrap(), 0.024, 1e-12));
    assert!(close(units::size("24 mm diameter").unwrap(), 0.024, 1e-12));
    let three = 3.0 * 0.0254 / std::f64::consts::PI;
    assert!(close(units::size("3 in circ").unwrap(), three, 1e-12));
    assert!(close(
        units::size("3 inch circumference").unwrap(),
        three,
        1e-12
    ));
    assert!(close(units::size("3in circ").unwrap(), three, 1e-12));
    assert!(close(units::size("3 in girth").unwrap(), three, 1e-12));
    assert!(units::size("0 mm").is_err());
    assert!(units::size("3 circ").is_err());
}

#[test]
fn sizes_print_by_diameter_or_girth() {
    let d = 3.0 * 0.0254 / std::f64::consts::PI;
    assert_eq!(System::Imperial.size(d), "3.00 in circ");
    assert_eq!(System::Metric.size(d), "24.3 mm");
}

#[test]
fn every_dimension_prints_in_both_systems() {
    for d in Dimension::ALL {
        for sys in [System::Metric, System::Imperial] {
            let shown = sys.show(d, 1.0);
            assert!(!shown.contains("NaN") && !shown.is_empty(), "{d:?} {shown}");
        }
    }
    assert_eq!(
        System::Imperial.show(Dimension::LinearDensity, 4960.55),
        "300 ft/lb"
    );
    assert_eq!(System::Metric.show(Dimension::Tenacity, 0.5), "50.0 cN/tex");
}

#[test]
fn percentages_need_their_sign() {
    assert!((units::percent("12%").unwrap() - 0.12).abs() < 1e-12);
    assert!((units::percent(" 2.5 % ").unwrap() - 0.025).abs() < 1e-12);
    assert!((units::percent("-3%").unwrap() + 0.03).abs() < 1e-12);
    assert!(units::percent("12").is_err());
    assert!(units::percent("lots%").is_err());
    assert!(units::percent("inf%").is_err());
    assert!(units::percent("%").is_err());
}

#[test]
fn every_unit_round_trips_through_the_base() {
    for d in Dimension::ALL {
        for (name, _) in units::units_of(d) {
            for v in [0.37, 1.0, 12.5, 480.0] {
                let base = units::to_base(d, v, name).unwrap();
                let back = units::from_base(d, base, name).unwrap();
                assert!(
                    (back - v).abs() < 1e-9 * v,
                    "{d:?} {name}: {v} came back {back}"
                );
                let read = units::read(d, &format!("{v} {name}")).unwrap();
                assert!((read - base).abs() <= 1e-12 * base.abs(), "{d:?} {name}");
            }
        }
    }
}
