mod common;

use common::{ok, run};

fn example(name: &str) -> String {
    format!("{}/examples/{name}", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn both_examples_read() {
    for name in ["brackenholme.toml", "saltcote.toml"] {
        let b = strandwright::book::read(std::path::Path::new(&example(name))).unwrap();
        assert!(!b.orders.is_empty(), "{name}");
        for o in &b.orders {
            o.design().unwrap();
            assert!(b.stock_of(o.spec.fibre).is_some(), "{name} {}", o.id);
        }
    }
}

#[test]
fn info_summarises_a_book() {
    let out = ok(&["info", &example("brackenholme.toml")]);
    assert!(out.starts_with("ropery:   Brackenholme Ropery"), "{out}");
    assert!(out.contains("BH-103"), "{out}");
    assert!(out.contains("Upper Dale Canal Society"), "{out}");
    assert!(out.contains("5 orders"), "{out}");
    assert!(out.contains("2025-05-05"), "{out}");
}

#[test]
fn info_follows_the_books_units_unless_told() {
    let out = ok(&["info", &example("saltcote.toml")]);
    assert!(out.contains(" in circ polypropylene hawser"), "{out}");
    assert!(out.contains(" lb"), "{out}");
    let out = ok(&["--imperial", "info", &example("brackenholme.toml")]);
    assert!(out.contains(" in circ manila"), "{out}");
}

#[test]
fn info_on_a_missing_book() {
    let (code, out) = run(&["info", "no-such-book.toml"]);
    assert_eq!(code, 2);
    assert!(out.contains("no-such-book.toml"), "{out}");
}
