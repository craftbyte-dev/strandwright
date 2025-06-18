//! The fourth example: a cooperative ropery's busy book, generated from a seed, with its own
//! tested hemp, shared runs, three ropes too light for their loads and a short nylon store.

mod common;

use strandwright::{book, check, plan, schedule};

fn path() -> String {
    format!("{}/examples/thornbury.toml", env!("CARGO_MANIFEST_DIR"))
}

fn load() -> book::Book {
    book::read(std::path::Path::new(&path())).unwrap()
}

#[test]
fn the_book_uses_its_own_hemp() {
    let b = load();
    assert_eq!(b.orders.len(), 24);
    assert_eq!(b.fibres.len(), 1);
    let own = b.fibres[0];
    assert_eq!(own.name, "thornbury hemp");
    let users: Vec<&str> = b
        .orders
        .iter()
        .filter(|o| o.spec.fibre.name == own.name)
        .map(|o| o.id.as_str())
        .collect();
    assert!(!users.is_empty());
    assert!(b.stock_of(own).is_some());
}

#[test]
fn ropes_of_a_make_share_their_runs() {
    let b = load();
    let runs = plan::runs(&b).unwrap();
    let ropes: usize = b.orders.iter().map(|o| o.count).sum();
    assert!(
        runs.len() * 2 < ropes,
        "{} runs for {ropes} ropes",
        runs.len()
    );
    assert!(runs.iter().all(|r| !r.too_long(&b.ropery.walk)));
    assert!(
        runs.iter().any(|r| r.orders().len() > 1),
        "some run carries two orders"
    );
}

#[test]
fn the_check_finds_the_light_ropes_and_the_short_store() {
    let found = check::check(&load()).unwrap();
    let mut light: Vec<&str> = found
        .iter()
        .filter(|f| f.rule == "strength")
        .filter_map(|f| f.order.as_deref())
        .collect();
    light.sort();
    assert_eq!(light, vec!["TH-18", "TH-19", "TH-23"]);
    let stock: Vec<_> = found.iter().filter(|f| f.rule == "stock").collect();
    assert_eq!(stock.len(), 1);
    assert!(stock[0].message.contains("nylon"), "{}", stock[0].message);
    assert_eq!(found.len(), 4, "{found:?}");
}

#[test]
fn everything_is_done_before_the_closed_day_and_on_time() {
    let b = load();
    let runs = plan::runs(&b).unwrap();
    let slots = schedule::schedule(&b, &runs, None).unwrap();
    assert!(slots.iter().all(|s| s.late().is_none()));
    let last = slots.iter().map(|s| s.end_date).max().unwrap();
    assert!(last < b.ropery.closed[0], "{last}");
}

#[test]
fn the_cost_comes_out_for_every_order() {
    let out = common::ok(&["cost", &path()]);
    assert_eq!(
        out.lines().filter(|l| l.starts_with("TH-")).count(),
        24,
        "{out}"
    );
}
