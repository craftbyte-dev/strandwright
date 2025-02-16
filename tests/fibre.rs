use strandwright::fibre::{self, Grade, Origin};

#[test]
fn every_fibre_has_sensible_figures() {
    for f in fibre::all() {
        assert!(
            (800.0..2000.0).contains(&f.density),
            "{} density {}",
            f.name,
            f.density
        );
        assert!(f.tenacity > 0.05 && f.tenacity < 4.0, "{}", f.name);
        assert!(f.wet > 0.5 && f.wet < 1.5, "{}", f.name);
        assert!(f.elongation > 0.0 && f.elongation < 0.5, "{}", f.name);
        assert!((0.0..0.2).contains(&f.regain), "{}", f.name);
        assert!(!f.note.is_empty());
        assert_eq!(f.name, f.name.to_ascii_lowercase());
    }
}

#[test]
fn names_are_unique_across_names_and_aliases() {
    let mut seen = std::collections::HashSet::new();
    for f in fibre::all() {
        assert!(seen.insert(f.name), "{} twice", f.name);
        for a in f.aliases {
            assert!(seen.insert(a), "{a} twice");
        }
    }
}

#[test]
fn fibres_are_found_by_name_or_alias_in_any_case() {
    assert_eq!(fibre::named("Manila").unwrap().name, "manila");
    assert_eq!(fibre::named(" abaca ").unwrap().name, "manila");
    assert_eq!(fibre::named("LINEN").unwrap().name, "flax");
    assert!(fibre::named("unobtainium").is_err());
}

#[test]
fn manila_stress_and_breaking_length() {
    let m = fibre::named("manila").unwrap();
    // 0.40 N/tex at 1500 kg/m3 is 600 MPa
    assert!((m.stress() - 600e6).abs() < 1.0);
    // about 40.8 km before a hanging fibre parts under its own weight
    assert!((m.breaking_length() - 40.79).abs() < 0.01);
}

#[test]
fn natural_fibres_are_staple_and_hemp_is_stronger_wet() {
    for f in fibre::all().filter(|f| f.origin == Origin::Natural) {
        assert!(f.is_staple(), "{}", f.name);
    }
    let hemp = fibre::named("hemp").unwrap();
    assert!(hemp.wet_factor(true) > hemp.wet_factor(false));
    assert_eq!(hemp.wet_factor(false), 1.0);
}

#[test]
fn coir_floats_and_resists_rot() {
    let c = fibre::named("coconut").unwrap();
    assert!(c.floats);
    assert_eq!(c.rot, Grade::Excellent);
    assert!(Grade::Excellent > Grade::Poor);
    assert_eq!(Grade::Fair.word(), "fair");
}

#[test]
fn sisal_is_about_four_fifths_of_manila() {
    let ratio = fibre::named("sisal").unwrap().tenacity / fibre::named("manila").unwrap().tenacity;
    assert!((0.7..0.85).contains(&ratio), "{ratio}");
}

#[test]
fn synthetics_are_continuous_filament() {
    let synthetic: Vec<_> = fibre::all()
        .filter(|f| f.origin == Origin::Synthetic)
        .collect();
    assert_eq!(synthetic.len(), 6);
    for f in synthetic {
        assert!(!f.is_staple(), "{}", f.name);
        assert!(f.melts < 500.0);
    }
}

#[test]
fn the_light_synthetics_float() {
    for name in ["polypropylene", "polyethylene", "dyneema"] {
        let f = fibre::named(name).unwrap();
        assert!(f.floats && f.density < 1025.0, "{name}");
    }
    assert!(!fibre::named("polyester").unwrap().floats);
}

#[test]
fn nylon_loses_strength_wet_and_polyester_does_not() {
    assert!(fibre::named("nylon 6.6").unwrap().wet < 0.9);
    assert_eq!(fibre::named("Terylene").unwrap().wet, 1.0);
}

#[test]
fn hmpe_is_the_strongest_for_its_weight() {
    let best = fibre::all()
        .max_by(|a, b| a.breaking_length().total_cmp(&b.breaking_length()))
        .unwrap();
    assert_eq!(best.name, "hmpe");
}

#[test]
fn a_misspelt_fibre_suggests_the_nearest_name() {
    let e = fibre::named("manilla").unwrap_err().to_string();
    assert!(e.contains("did you mean manila"), "{e}");
    let e = fibre::named("polyster").unwrap_err().to_string();
    assert!(e.contains("did you mean polyester"), "{e}");
    let e = fibre::named("granite").unwrap_err().to_string();
    assert!(!e.contains("did you mean"), "{e}");
    assert_eq!(fibre::named("nylon  6.6").unwrap().name, "nylon");
}

#[test]
fn edit_distance_counts_changes() {
    assert_eq!(fibre::distance("", "abc"), 3);
    assert_eq!(fibre::distance("kitten", "sitting"), 3);
    assert_eq!(fibre::distance("hemp", "hemp"), 0);
    assert_eq!(fibre::distance("jute", "jut"), 1);
}
