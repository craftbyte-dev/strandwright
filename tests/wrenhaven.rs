//! The third example: a museum ropewalk's rigging order for a ketch's restoration, in imperial
//! units, with a cable, hard laid shrouds, a left laid rope and full tarring.

mod common;

use strandwright::book;
use strandwright::construction::Kind;
use strandwright::yarn::Hand;

fn path() -> String {
    format!("{}/examples/wrenhaven.toml", env!("CARGO_MANIFEST_DIR"))
}

fn load() -> book::Book {
    book::read(std::path::Path::new(&path())).unwrap()
}

#[test]
fn the_book_holds_every_kind_of_lay() {
    let b = load();
    assert_eq!(b.order("MR-1").unwrap().spec.construction.kind, Kind::Cable);
    assert_eq!(
        b.order("MR-2").unwrap().spec.construction.kind,
        Kind::Shroud
    );
    let left = b.order("MR-3").unwrap();
    assert_eq!(left.spec.construction.lay, Hand::S);
    let d = left.design().unwrap();
    assert_eq!(d.rope.construction.yarn_hand(), Hand::S);
}

#[test]
fn every_rope_fits_the_walk_in_one_run_a_make() {
    let b = load();
    let runs = strandwright::plan::runs(&b).unwrap();
    assert_eq!(runs.len(), 4);
    assert!(runs.iter().all(|r| !r.too_long(&b.ropery.walk)));
}

#[test]
fn the_only_finding_is_the_untarred_hemp() {
    let f = strandwright::check::check(&load()).unwrap();
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].rule, "rot");
    assert_eq!(f[0].order.as_deref(), Some("MR-4"));
}

#[test]
fn the_tarred_orders_pay_for_tar_and_the_cost_reads_by_the_fathom() {
    let out = common::ok(&["cost", &path()]);
    assert!(out.starts_with("in GBP, the last column a fathom"), "{out}");
    let head = out.lines().nth(2).unwrap();
    assert!(head.trim_end().ends_with("a fathom"), "{head}");
    let tar = |id: &str| -> f64 {
        let line = out.lines().find(|l| l.starts_with(id)).unwrap();
        line.split_whitespace().nth(2).unwrap().parse().unwrap()
    };
    assert!(tar("MR-1") > 0.0 && tar("MR-2") > 0.0);
    assert_eq!(tar("MR-3"), 0.0);
}

#[test]
fn the_cable_goes_last_and_everything_is_on_time() {
    let out = common::ok(&["schedule", &path()]);
    let last = out.lines().filter(|l| l.contains("MR-")).last().unwrap();
    assert!(last.contains("MR-1") && last.contains("cable"), "{out}");
    assert!(!out.contains("late"), "{out}");
}
