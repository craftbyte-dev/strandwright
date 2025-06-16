mod common;

use strandwright::template::{self, Starter};
use strandwright::units::System;

fn starter(system: System) -> Starter {
    Starter {
        name: "Lower Walk".to_string(),
        walk: 250.0,
        system,
        fibre: "hemp".to_string(),
        currency: "EUR".to_string(),
    }
}

#[test]
fn the_template_reads_back_as_a_book() {
    for sys in [System::Metric, System::Imperial] {
        let text = template::order_book(&starter(sys)).unwrap();
        let b = strandwright::book::parse(&text).unwrap();
        assert_eq!(b.ropery.name, "Lower Walk");
        assert_eq!(b.ropery.system, sys);
        assert_eq!(b.orders.len(), 1);
        assert_eq!(b.stock[0].fibre.name, "hemp");
        assert_eq!(b.ropery.currency, "EUR");
        assert!(
            (b.ropery.walk.length - 250.0).abs() < 0.2,
            "{}",
            b.ropery.walk.length
        );
        strandwright::check::check(&b).unwrap();
    }
}

#[test]
fn a_bad_starter_is_refused() {
    let mut s = starter(System::Metric);
    s.fibre = "string".to_string();
    assert!(template::order_book(&s).is_err());
    s.fibre = "hemp".to_string();
    s.walk = 0.0;
    assert!(template::order_book(&s).is_err());
}

#[test]
fn new_writes_the_template() {
    let out = common::ok(&[
        "new",
        "--name",
        "Lower Walk",
        "--walk",
        "250 m",
        "--fibre",
        "sisal",
    ]);
    assert!(out.contains("name = \"Lower Walk\""), "{out}");
    assert!(out.contains("fibre = \"sisal\""), "{out}");
    let dir = std::env::temp_dir().join(format!("strandwright-new-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("book.toml");
    let msg = common::ok(&[
        "--imperial",
        "new",
        "--name",
        "Up",
        "--output",
        path.to_str().unwrap(),
    ]);
    assert!(msg.contains("written to"), "{msg}");
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("units = \"imperial\""), "{text}");
    let info = common::ok(&["info", path.to_str().unwrap()]);
    assert!(info.contains("ropery:"), "{info}");
    assert_eq!(common::run(&["new", "--name", "X", "--walk", "-3 m"]).0, 2);
}

#[test]
fn the_template_carries_setup_and_closed_days() {
    let text = template::order_book(&starter(System::Metric)).unwrap();
    let b = strandwright::book::parse(&text).unwrap();
    assert_eq!(b.ropery.setup, 0.5);
    assert_eq!(b.ropery.closed.len(), 1);
    assert_eq!(b.ropery.closed[0].to_string(), "2025-08-25");
    assert!(text.contains("skipped by the schedule"));
}
