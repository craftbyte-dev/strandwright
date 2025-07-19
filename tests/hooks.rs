use strandwright::construction::{Construction, Kind};
use strandwright::fibre;
use strandwright::hooks::{self, Method};
use strandwright::rope::{Angles, Rope};

fn rope(kind: Kind) -> Rope {
    Rope::new(
        Construction::usual(kind),
        fibre::named("manila").unwrap(),
        3600.0,
        28,
        Angles::degrees(13.0, 30.0, 32.0, 28.0),
    )
    .unwrap()
}

#[test]
fn lengths_shorten_through_each_stage() {
    let r = rope(Kind::Hawser);
    let g = r.geometry().unwrap();
    let t = hooks::turns(&g, 300.0, Method::AfterTurn).unwrap();
    assert!((t.strand - 300.0 / g.strand_take_up).abs() < 1e-9);
    assert!((t.rope - t.strand / g.lay_take_up).abs() < 1e-9);
    assert!((t.forming_travel() + t.laying_travel() - (300.0 - t.rope)).abs() < 1e-9);
}

#[test]
fn forming_puts_in_the_strand_twist() {
    let r = rope(Kind::Hawser);
    let g = r.geometry().unwrap();
    let t = hooks::turns(&g, 300.0, Method::AfterTurn).unwrap();
    assert!((t.forming - g.strand_twist * t.strand).abs() < 1e-9);
    assert!((t.laying - t.rope / g.lay_length).abs() < 1e-9);
    // every turn of lay takes a turn out of each strand, given back by the after-turn
    assert!((t.after - t.laying).abs() < 1e-12);
}

#[test]
fn hardening_first_puts_the_same_turns_in_before() {
    let r = rope(Kind::Hawser);
    let g = r.geometry().unwrap();
    let a = hooks::turns(&g, 300.0, Method::AfterTurn).unwrap();
    let h = hooks::turns(&g, 300.0, Method::HardenFirst).unwrap();
    assert!((a.forming_total() - h.forming_total()).abs() < 1e-9);
    assert_eq!(h.after, 0.0);
    assert!(h.forming > a.forming);
}

#[test]
fn time_at_the_hooks() {
    let r = rope(Kind::Hawser);
    let g = r.geometry().unwrap();
    let a = hooks::turns(&g, 300.0, Method::AfterTurn).unwrap();
    let mins = a.minutes(60.0, 40.0).unwrap();
    let expect = a.forming / 60.0 + (a.laying / 40.0).max(a.after / 60.0);
    assert!((mins - expect).abs() < 1e-12);
    let h = hooks::turns(&g, 300.0, Method::HardenFirst).unwrap();
    assert!((h.minutes(60.0, 40.0).unwrap() - (h.forming / 60.0 + h.laying / 40.0)).abs() < 1e-12);
    assert!(a.minutes(0.0, 40.0).is_err());
    assert!(a.minutes(60.0, -1.0).is_err());
}

#[test]
fn a_cable_is_laid_a_second_time() {
    let r = rope(Kind::Cable);
    let g = r.geometry().unwrap();
    let (turns, cable) = hooks::cable_turns(&g, 200.0).unwrap();
    let c = g.cable.unwrap();
    assert!((cable - 200.0 / c.take_up).abs() < 1e-9);
    assert!((turns - cable / c.lay).abs() < 1e-9);
    let h = rope(Kind::Hawser).geometry().unwrap();
    assert!(hooks::cable_turns(&h, 200.0).is_err());
    assert!(hooks::cable_turns(&g, 0.0).is_err());
}

#[test]
fn methods_and_cranks() {
    assert_eq!(Method::parse("after turn").unwrap(), Method::AfterTurn);
    assert_eq!(Method::parse("Harden First").unwrap(), Method::HardenFirst);
    assert!(Method::parse("spin").is_err());
    assert_eq!(Method::AfterTurn.name(), "after-turn");
    assert_eq!(hooks::crank_turns(400.0, 4.0).unwrap(), 100.0);
    assert!(hooks::crank_turns(400.0, 0.0).is_err());
    let r = rope(Kind::Hawser);
    let g = r.geometry().unwrap();
    assert!(hooks::turns(&g, 0.0, Method::AfterTurn).is_err());
}

#[test]
fn a_tally_runs_from_nothing_to_the_whole_laying() {
    let r = rope(Kind::Hawser);
    let g = r.geometry().unwrap();
    let t = hooks::turns(&g, 300.0, Method::AfterTurn).unwrap();
    let lines = hooks::tally(&t, 10).unwrap();
    assert_eq!(lines.len(), 11);
    assert_eq!(lines[0].turns, 0.0);
    assert_eq!(lines[0].top, 0.0);
    let last = lines.last().unwrap();
    assert!((last.turns - t.laying).abs() < 1e-9);
    assert!((last.laid - t.rope).abs() < 1e-9);
    // at the end the top has run the strands' whole length
    assert!((last.top - t.strand).abs() < 1e-9);
    assert!(lines.windows(2).all(|w| w[1].top > w[0].top));
    assert!(hooks::tally(&t, 0).is_err());
    assert!(hooks::tally(&t, 500).is_err());
}
