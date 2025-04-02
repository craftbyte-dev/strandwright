use strandwright::fibre;
use strandwright::tar::{self, Level};

#[test]
fn heavier_tarring_takes_more_and_keeps_less() {
    for w in Level::ALL.windows(2) {
        assert!(w[1].take_up() > w[0].take_up());
        assert!(w[1].strength_kept() < w[0].strength_kept());
    }
    assert_eq!(Level::Full.strength_kept(), strandwright::strength::TARRED);
}

#[test]
fn tar_for_a_weight_of_yarn() {
    assert!((tar::tar_for(100.0, Level::Half).unwrap() - 10.0).abs() < 1e-12);
    assert!((tar::kettle_charge(12.0) - 14.0).abs() < 1e-12);
    assert!(tar::tar_for(0.0, Level::Half).is_err());
    assert!((tar::tarred_mass(0.4, Level::Full) - 0.472).abs() < 1e-12);
}

#[test]
fn kettle_time() {
    assert!((tar::kettle_minutes(12_000.0, 20.0, 6).unwrap() - 100.0).abs() < 1e-12);
    assert!(tar::kettle_minutes(12_000.0, 20.0, 0).is_err());
    assert!(tar::kettle_minutes(12_000.0, 0.0, 4).is_err());
}

#[test]
fn only_natural_fibre_is_tarred() {
    assert!(tar::check_fibre(fibre::named("hemp").unwrap()).is_ok());
    assert!(tar::check_fibre(fibre::named("polyester").unwrap()).is_err());
}

#[test]
fn levels_read() {
    assert_eq!(Level::parse("Fully Tarred").unwrap(), Level::Full);
    assert_eq!(Level::parse("dressed").unwrap(), Level::Light);
    assert!(Level::parse("dipped").is_err());
    for l in Level::ALL {
        assert_eq!(Level::parse(l.name()).unwrap(), l);
    }
}
