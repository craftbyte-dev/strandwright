use strandwright::construction::{Construction, Kind};
use strandwright::design::Hardness;
use strandwright::fibre;
use strandwright::measure;
use strandwright::rope::{Angles, Rope};

#[test]
fn measuring_a_designed_rope_gives_back_its_lay_angle() {
    for lay in [26.0, 32.0, 40.0] {
        let r = Rope::new(
            Construction::usual(Kind::Hawser),
            fibre::named("manila").unwrap(),
            3600.0,
            30,
            Angles::degrees(15.0, 30.0, lay, 30.0),
        )
        .unwrap();
        let g = r.geometry().unwrap();
        let m = measure::measure(3, g.diameter, g.lay_length).unwrap();
        assert!(
            (m.angle.to_degrees() - lay).abs() < 1e-6,
            "{lay}: {}",
            m.angle.to_degrees()
        );
        assert!((m.strand - g.strand_diameter).abs() < 1e-9);
        assert!((m.radius - g.lay_radius).abs() < 1e-9);
    }
}

#[test]
fn a_four_strand_rope_measures_too() {
    let r = Rope::new(
        Construction::usual(Kind::Shroud),
        fibre::named("hemp").unwrap(),
        3000.0,
        20,
        Angles::degrees(15.0, 30.0, 33.0, 30.0),
    )
    .unwrap();
    let g = r.geometry().unwrap();
    let m = measure::measure(4, g.diameter, g.lay_length).unwrap();
    assert!((m.angle.to_degrees() - 33.0).abs() < 1e-6);
}

#[test]
fn hardness_from_the_angle() {
    let soft = measure::measure(3, 0.024, 0.090).unwrap();
    let hard = measure::measure(3, 0.024, 0.050).unwrap();
    assert_eq!(soft.hardness(), Hardness::Soft);
    assert_eq!(hard.hardness(), Hardness::Hard);
    assert!(hard.take_up() > soft.take_up());
    assert!((soft.ratio() - 3.75).abs() < 1e-12);
    assert!((soft.turns_in(0.9) - 10.0).abs() < 1e-12);
}

#[test]
fn lays_counted_over_a_length() {
    assert!((measure::lay_from_count(10.0, 0.75).unwrap() - 0.075).abs() < 1e-15);
    assert!(measure::lay_from_count(0.0, 1.0).is_err());
    assert!(measure::lay_from_count(3.0, 0.0).is_err());
}

#[test]
fn measurements_out_of_reason_are_refused() {
    assert!(measure::measure(2, 0.024, 0.07).is_err());
    assert!(measure::measure(9, 0.024, 0.07).is_err());
    assert!(measure::measure(3, 0.0, 0.07).is_err());
    assert!(measure::measure(3, 0.024, 0.0).is_err());
    assert!(measure::measure(3, 0.024, 0.02).is_err());
}
