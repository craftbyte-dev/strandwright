mod common;

use strandwright::spinning::{Frame, Hand};

#[test]
fn a_hand_spinner_keeps_step_with_the_wheel() {
    let h = Hand::new(0.8, 40.0).unwrap();
    let rpm = h.wheel_rpm(35.0);
    assert!((rpm - 35.0 * 0.8 * 60.0 / 40.0).abs() < 1e-12);
    assert!((h.twist_at(rpm) - 35.0).abs() < 1e-12);
    // a faster pace with the same wheel puts in less twist
    let quick = Hand::new(1.2, 40.0).unwrap();
    assert!(quick.twist_at(rpm) < 35.0);
}

#[test]
fn a_hand_spinner_spins_half_the_day() {
    let h = Hand::new(0.8, 40.0).unwrap();
    assert!((h.metres_an_hour() - 1440.0).abs() < 1e-9);
    assert!((h.kg_an_hour(3600.0) - 1440.0 * 3.6e-3).abs() < 1e-12);
    assert!((h.hours_for(84, 300.0) - 84.0 * 300.0 / 1440.0).abs() < 1e-9);
    assert!(Hand::new(0.0, 40.0).is_err());
    assert!(Hand::new(0.8, 0.0).is_err());
}

#[test]
fn a_frame_spins_far_faster() {
    let f = Frame::new(0.5, 0.85).unwrap();
    assert!((f.flyer_rpm(35.0) - 1050.0).abs() < 1e-9);
    assert!(f.kg_an_hour(3600.0) > Hand::new(0.8, 40.0).unwrap().kg_an_hour(3600.0));
    assert!(Frame::new(0.5, 1.5).is_err());
    assert!(Frame::new(0.0, 0.5).is_err());
}

#[test]
fn the_spin_command() {
    let out = common::ok(&["spin", "--fibre", "hemp", "--count", "300 ft/lb"]);
    for label in ["yarn:", "wheel:", "spins:", "frame:"] {
        assert!(out.contains(label), "{label}: {out}");
    }
    let out = common::ok(&[
        "spin",
        "--fibre",
        "hemp",
        "--count",
        "300 ft/lb",
        "--yarns",
        "84",
        "--walk",
        "300 m",
    ]);
    assert!(out.contains("84 yarns"), "{out}");
    assert_eq!(
        common::run(&[
            "spin",
            "--fibre",
            "hemp",
            "--count",
            "300 ft/lb",
            "--pace",
            "0 m/s"
        ])
        .0,
        2
    );
}
