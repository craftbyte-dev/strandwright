use strandwright::book;
use strandwright::date::Date;
use strandwright::plan;
use strandwright::schedule;
use strandwright::splice;

fn example(name: &str) -> book::Book {
    let p = format!("{}/examples/{name}", env!("CARGO_MANIFEST_DIR"));
    book::read(std::path::Path::new(&p)).unwrap()
}

#[test]
fn runs_go_in_order_of_their_due_dates() {
    let b = example("brackenholme.toml");
    let runs = plan::runs(&b).unwrap();
    let slots = schedule::schedule(&b, &runs, None).unwrap();
    assert_eq!(slots.len(), runs.len());
    let dues: Vec<i64> = slots.iter().map(|s| s.due.unwrap().number()).collect();
    assert!(dues.windows(2).all(|w| w[0] <= w[1]), "{dues:?}");
}

#[test]
fn the_walk_lays_one_run_at_a_time() {
    let b = example("brackenholme.toml");
    let runs = plan::runs(&b).unwrap();
    let slots = schedule::schedule(&b, &runs, None).unwrap();
    for w in slots.windows(2) {
        assert!(w[1].start >= w[0].end - 1e-9);
    }
    for s in &slots {
        assert!((s.end - s.start - s.work.walk()).abs() < 1e-9);
        assert!(s.work.spinning > 0.0 && s.work.laying > 0.0 && s.work.drawing > 0.0);
        assert!(!s.start_date.is_weekend() && !s.end_date.is_weekend());
    }
}

#[test]
fn work_starts_no_sooner_than_its_yarn() {
    let b = example("saltcote.toml");
    let runs = plan::runs(&b).unwrap();
    let slots = schedule::schedule(&b, &runs, None).unwrap();
    let mut spun = 0.0;
    for s in &slots {
        spun += s.work.spinning;
        assert!(s.start >= spun - 1e-9);
    }
}

#[test]
fn hours_become_working_days() {
    let b = example("brackenholme.toml");
    let r = &b.ropery;
    let mon = Date::new(2025, 5, 5).unwrap();
    assert_eq!(schedule::date_at(r, mon, 0.0), mon);
    assert_eq!(schedule::date_at(r, mon, r.hours), mon);
    assert_eq!(
        schedule::date_at(r, mon, r.hours + 0.1),
        Date::new(2025, 5, 6).unwrap()
    );
    // five working days on is the next Monday
    assert_eq!(
        schedule::date_at(r, mon, 5.0 * r.hours + 1.0),
        Date::new(2025, 5, 12).unwrap()
    );
    let sat = Date::new(2025, 5, 10).unwrap();
    assert_eq!(
        schedule::date_at(r, sat, 1.0),
        Date::new(2025, 5, 12).unwrap()
    );
}

#[test]
fn a_late_finish_is_counted() {
    let b = example("brackenholme.toml");
    let runs = plan::runs(&b).unwrap();
    let late = Date::new(2025, 7, 1).unwrap();
    let slots = schedule::schedule(&b, &runs, Some(late)).unwrap();
    assert!(slots.iter().all(|s| s.late().is_some()));
    let early = schedule::schedule(&b, &runs, Some(Date::new(2025, 1, 6).unwrap())).unwrap();
    assert!(early.iter().all(|s| s.late().is_none()));
}

#[test]
fn a_schedule_needs_a_start() {
    let b = book::parse("[ropery]\nname = \"R\"\nwalk = \"200 m\"\n").unwrap();
    assert!(schedule::schedule(&b, &[], None).is_err());
    assert!(
        schedule::schedule(&b, &[], Some(Date::new(2025, 1, 6).unwrap()))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn synthetic_splices_take_longer() {
    let m = strandwright::fibre::named("manila").unwrap();
    let n = strandwright::fibre::named("nylon").unwrap();
    assert!(
        schedule::splice_minutes(splice::Kind::Eye, n)
            > schedule::splice_minutes(splice::Kind::Eye, m)
    );
    assert!(
        schedule::splice_minutes(splice::Kind::Long, m)
            > schedule::splice_minutes(splice::Kind::Short, m)
    );
}

#[test]
fn working_days_count_by_the_week() {
    // a ropery with no closed days, so only weekends are skipped
    let b = book::parse("[ropery]\nname = \"R\"\nwalk = \"300 m\"\nhours = 7.5\n").unwrap();
    let r = &b.ropery;
    let mon = Date::new(2025, 5, 5).unwrap();
    // step by step and by whole weeks must agree, for every count of days up to a quarter
    let mut stepped = mon;
    for days in 0..70 {
        let hours = days as f64 * r.hours + 0.5;
        assert_eq!(schedule::date_at(r, mon, hours), stepped, "{days} days");
        stepped = stepped.add_days(1).working_day();
    }
    let far = schedule::date_at(r, mon, 1e12);
    assert!(far.year > 2025);
}

#[test]
fn closed_days_are_skipped_and_setup_is_paid_for() {
    let text = "[ropery]\nname = \"R\"\nwalk = \"300 m\"\nhours = 8.0\nsetup = \"1 h\"\nclosed = [\"2025-05-06\", \"2025-05-07\"]\n";
    let b = book::parse(text).unwrap();
    assert_eq!(b.ropery.setup, 1.0);
    let mon = Date::new(2025, 5, 5).unwrap();
    assert_eq!(schedule::date_at(&b.ropery, mon, 0.0), mon);
    // the next working day after Monday is Thursday, the Tuesday and Wednesday being shut
    assert_eq!(
        schedule::date_at(&b.ropery, mon, 9.0),
        Date::new(2025, 5, 8).unwrap()
    );
    let shut = Date::new(2025, 5, 6).unwrap();
    assert_eq!(
        schedule::date_at(&b.ropery, shut, 1.0),
        Date::new(2025, 5, 8).unwrap()
    );
    let plain = book::parse("[ropery]\nname = \"R\"\nwalk = \"300 m\"\n").unwrap();
    assert_eq!(plain.ropery.setup, 0.5);
    assert!(
        book::parse("[ropery]\nname = \"R\"\nwalk = \"300 m\"\nclosed = [\"someday\"]\n").is_err()
    );
}

#[test]
fn every_run_carries_its_setup() {
    let b = example("brackenholme.toml");
    let runs = plan::runs(&b).unwrap();
    let w = schedule::work(&b, &runs[0]).unwrap();
    assert_eq!(w.setup, b.ropery.setup);
    assert!((w.walk() - (w.setup + w.drawing + w.laying + w.finishing)).abs() < 1e-12);
}
