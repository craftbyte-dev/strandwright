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

#[test]
fn plan_lists_runs_and_fibre() {
    let out = ok(&["plan", &example("brackenholme.toml")]);
    assert!(out.contains("runs of the 300.00 m walk"), "{out}");
    assert!(out.contains("BH-104/1"), "{out}");
    assert!(out.contains("BH-104/4"), "{out}");
    assert!(out.contains("spare"), "{out}");
    assert!(out.lines().any(|l| l.starts_with("manila")), "{out}");
    assert!(out.contains("to buy"), "{out}");
}

#[test]
fn plan_exits_three_when_a_rope_is_too_long() {
    let dir = std::env::temp_dir().join(format!("strandwright-books-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("long.toml");
    std::fs::write(
        &path,
        "[ropery]\nname = \"R\"\nwalk = \"100 m\"\n[[order]]\nid = \"L1\"\ncustomer = \"c\"\nfibre = \"hemp\"\nsize = \"16 mm\"\nlength = \"200 m\"\n",
    )
    .unwrap();
    let (code, out) = run(&["plan", path.to_str().unwrap()]);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("longer than the walk"), "{out}");
    assert!(out.contains("1 runs need more walk"), "{out}");
}

#[test]
fn schedule_from_the_books_start() {
    let out = ok(&["schedule", &example("brackenholme.toml")]);
    assert!(out.contains("2025-05-05"), "{out}");
    assert!(out.contains("hours on the walk"), "{out}");
    assert!(out.contains("BH-101"), "{out}");
    assert!(!out.contains("days late"), "{out}");
}

#[test]
fn schedule_from_a_late_start_flags_the_orders() {
    let (code, out) = run(&[
        "schedule",
        &example("saltcote.toml"),
        "--from",
        "2025-08-04",
    ]);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("days late"), "{out}");
    assert!(out.contains("finish after their due date"), "{out}");
    assert_eq!(
        run(&["schedule", &example("saltcote.toml"), "--from", "next week"]).0,
        2
    );
}

#[test]
fn cost_prices_every_order() {
    let out = ok(&["cost", &example("brackenholme.toml")]);
    assert!(out.starts_with("in GBP, the last column a metre"), "{out}");
    for id in ["BH-101", "BH-102", "BH-103", "BH-104", "BH-105"] {
        assert!(out.contains(id), "{id}: {out}");
    }
    assert!(out.contains("margin of 15%"), "{out}");
    let out = ok(&["cost", &example("saltcote.toml")]);
    assert!(out.contains("a fathom"), "{out}");
}

#[test]
fn check_a_clean_book_and_a_faulty_one() {
    let (code, out) = run(&["check", &example("saltcote.toml")]);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("SC-23  torque"), "{out}");
    assert!(out.contains("SC-21  sunlight"), "{out}");
    assert!(out.contains("0 faults, 2 warnings"), "{out}");
    let dir = std::env::temp_dir().join(format!("strandwright-check-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let clean = dir.join("clean.toml");
    std::fs::write(&clean, "[ropery]\nname = \"R\"\nwalk = \"300 m\"\n[[order]]\nid = \"C1\"\ncustomer = \"c\"\nfibre = \"hemp\"\nsize = \"16 mm\"\nlength = \"50 m\"\n").unwrap();
    let out = ok(&["check", clean.to_str().unwrap()]);
    assert!(out.contains("nothing to look at"), "{out}");
    let path = dir.join("bad.toml");
    std::fs::write(&path, "[ropery]\nname = \"R\"\nwalk = \"100 m\"\n[[order]]\nid = \"L1\"\ncustomer = \"c\"\nfibre = \"hemp\"\nsize = \"16 mm\"\nlength = \"200 m\"\n").unwrap();
    let (code, out) = run(&["check", path.to_str().unwrap()]);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("fault"), "{out}");
    assert!(out.contains("1 faults, 0 warnings"), "{out}");
}

#[test]
fn breaks_sums_up_a_record() {
    let out = ok(&["breaks", &example("brackenholme-breaks.csv")]);
    assert!(out.starts_with("12 samples"), "{out}");
    assert!(out.lines().any(|l| l.starts_with("free ")), "{out}");
    assert!(out.lines().any(|l| l.starts_with("jaw ")), "{out}");
    assert!(out.lines().any(|l| l.starts_with("splice ")), "{out}");
    assert!(out.contains("characteristic:"), "{out}");
    assert!(out.contains("weibull:"), "{out}");
    assert!(!out.contains("verdict"), "{out}");
}

#[test]
fn breaks_judged_against_the_rope_or_a_minimum() {
    // every break clears the rope's figure, but the spread puts the characteristic below it
    let (code, out) = run(&[
        "breaks",
        &example("brackenholme-breaks.csv"),
        "--fibre",
        "manila",
        "--size",
        "24 mm",
    ]);
    assert_eq!(code, 3, "{out}");
    assert!(
        out.contains("the characteristic strength is below it"),
        "{out}"
    );
    assert!(!out.contains("broke below it"), "{out}");
    let out = ok(&[
        "breaks",
        &example("brackenholme-breaks.csv"),
        "--minimum",
        "30 kN",
    ]);
    assert!(out.contains("meets 30.00 kN"), "{out}");
    let (code, out) = run(&[
        "breaks",
        &example("brackenholme-breaks.csv"),
        "--minimum",
        "45 kN",
    ]);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("falls short of"), "{out}");
    assert_eq!(run(&["breaks", "no-such.csv"]).0, 2);
}

#[test]
fn log_lists_every_rope_and_flags_the_rotten_one() {
    let (code, out) = run(&["log", &example("brackenholme-log.toml")]);
    assert_eq!(code, 3, "{out}");
    for id in ["SH-07", "FM-02", "UD-11", "KG-01"] {
        assert!(out.contains(id), "{id}: {out}");
    }
    assert!(out.contains("rot in the yarns"), "{out}");
    assert!(out.contains("never"), "{out}");
    assert!(out.contains("1 ropes to cut up"), "{out}");
}

#[test]
fn log_one_rope_with_its_history() {
    let out = ok(&["log", &example("brackenholme-log.toml"), "--rope", "SH-07"]);
    assert!(out.contains("Saltmarsh north quay"), "{out}");
    assert!(out.contains("2024-04-08"), "{out}");
    assert!(out.contains("fit a chafe sleeve"), "{out}");
    let (code, out) = run(&["log", &example("brackenholme-log.toml"), "--rope", "FM-02"]);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("rot. dark powdery heart"), "{out}");
    assert_eq!(
        run(&["log", &example("brackenholme-log.toml"), "--rope", "XX"]).0,
        2
    );
    assert_eq!(
        run(&["log", &example("brackenholme-log.toml"), "--on", "soon"]).0,
        2
    );
}

#[test]
fn quote_prices_one_rope() {
    let out = ok(&[
        "quote",
        &example("brackenholme.toml"),
        "--fibre",
        "hemp",
        "--size",
        "20 mm",
        "--length",
        "30 m",
        "--count",
        "2",
        "--ends",
        "eye,back",
        "--eye",
        "300 mm",
        "--tarred",
        "half",
    ]);
    assert!(out.contains("Brackenholme Ropery"), "{out}");
    assert!(out.contains("tar:"), "{out}");
    assert!(out.contains("GBP a metre"), "{out}");
    let out = ok(&[
        "quote",
        &example("saltcote.toml"),
        "--fibre",
        "nylon",
        "--size",
        "2 in circ",
        "--length",
        "20 fathom",
    ]);
    assert!(out.contains("a fathom"), "{out}");
    assert!(!out.contains("tar:"), "{out}");
}

#[test]
fn quote_flags_what_it_cannot_price() {
    let (code, out) = run(&[
        "quote",
        &example("brackenholme.toml"),
        "--fibre",
        "jute",
        "--size",
        "10 mm",
        "--length",
        "20 m",
    ]);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("no price for jute"), "{out}");
    let (code, out) = run(&[
        "quote",
        &example("brackenholme.toml"),
        "--fibre",
        "hemp",
        "--size",
        "10 mm",
        "--length",
        "400 m",
    ]);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("longer than the walk"), "{out}");
    assert_eq!(
        run(&[
            "quote",
            &example("brackenholme.toml"),
            "--fibre",
            "hemp",
            "--size",
            "10 mm",
            "--length",
            "20 m",
            "--ends",
            "eye"
        ])
        .0,
        2
    );
    assert_eq!(
        run(&[
            "quote",
            &example("brackenholme.toml"),
            "--fibre",
            "nylon",
            "--size",
            "10 mm",
            "--length",
            "20 m",
            "--tarred",
            "full"
        ])
        .0,
        2
    );
    assert_eq!(
        run(&[
            "quote",
            &example("brackenholme.toml"),
            "--fibre",
            "hemp",
            "--size",
            "10 mm",
            "--length",
            "20 m",
            "--count",
            "0"
        ])
        .0,
        2
    );
}

#[test]
fn log_due_lists_the_ropes_to_inspect() {
    let (code, out) = run(&[
        "log",
        &example("brackenholme-log.toml"),
        "--due",
        "2025-12-31",
    ]);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("FM-02") && out.contains("cut it up"), "{out}");
    assert!(out.contains("overdue"), "{out}");
    let out = ok(&[
        "log",
        &example("brackenholme-log.toml"),
        "--due",
        "2020-01-01",
    ]);
    assert!(out.contains("no rope is due"), "{out}");
    assert_eq!(
        run(&[
            "log",
            &example("brackenholme-log.toml"),
            "--due",
            "2025-12-31",
            "--rope",
            "FM-02"
        ])
        .0,
        2
    );
}

#[test]
fn log_add_writes_an_inspection_into_a_copy() {
    let dir = std::env::temp_dir().join(format!("strandwright-logadd-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let copy = dir.join("log.toml");
    std::fs::copy(example("brackenholme-log.toml"), &copy).unwrap();
    let p = copy.to_str().unwrap();
    let out = ok(&[
        "log",
        p,
        "--rope",
        "KG-01",
        "--add",
        "2025-06-30",
        "--wear",
        "1%",
        "--note",
        "first look",
    ]);
    assert!(
        out.contains("inspection of KG-01 on 2025-06-30 written"),
        "{out}"
    );
    assert!(out.contains("first look"), "{out}");
    let text = std::fs::read_to_string(&copy).unwrap();
    assert!(text.contains("note = \"first look\""), "{text}");
    assert_eq!(run(&["log", p, "--add", "2025-06-30"]).0, 2);
    assert_eq!(
        run(&[
            "log",
            p,
            "--rope",
            "KG-01",
            "--add",
            "2025-06-30",
            "--wear",
            "lots"
        ])
        .0,
        2
    );
}

#[test]
fn breaks_against_a_second_record() {
    let dir = std::env::temp_dir().join(format!("strandwright-against-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let strong = dir.join("strong.csv");
    std::fs::write(&strong, "load\n46 kN\n47 kN\n45.5 kN\n46.5 kN\n47.5 kN\n").unwrap();
    let out = ok(&[
        "breaks",
        &example("brackenholme-breaks.csv"),
        "--against",
        strong.to_str().unwrap(),
    ]);
    assert!(out.contains("the second is stronger"), "{out}");
    let out = ok(&[
        "breaks",
        &example("brackenholme-breaks.csv"),
        "--against",
        &example("brackenholme-breaks.csv"),
    ]);
    assert!(out.contains("no difference"), "{out}");
}

#[test]
fn no_example_book_is_due_on_a_day_its_ropery_is_shut() {
    for name in [
        "brackenholme.toml",
        "saltcote.toml",
        "wrenhaven.toml",
        "thornbury.toml",
    ] {
        let b = strandwright::book::read(std::path::Path::new(&example(name))).unwrap();
        for o in &b.orders {
            let Some(due) = o.due else { continue };
            assert!(
                !due.is_weekend(),
                "{name} {} is due on a weekend, {due}",
                o.id
            );
            assert!(
                !b.ropery.closed.contains(&due),
                "{name} {} is due on a closed day",
                o.id
            );
            if let Some(start) = b.ropery.start {
                assert!(
                    due >= start,
                    "{name} {} is due before the walk starts",
                    o.id
                );
            }
        }
    }
}

#[test]
fn cost_by_the_run() {
    let out = ok(&["cost", &example("brackenholme.toml"), "--runs"]);
    assert!(out.starts_with("in GBP, labour with its overhead"), "{out}");
    assert!(out.contains("7 runs cost"), "{out}");
    assert_eq!(
        out.lines()
            .filter(|l| l.chars().next().is_some_and(|c| c.is_ascii_digit()) && l.contains(" mm "))
            .count(),
        7,
        "{out}"
    );
}

#[test]
fn a_ropery_shows_its_own_fibres() {
    let out = ok(&["info", &example("thornbury.toml")]);
    assert!(out.contains("own fibre"), "{out}");
    assert!(out.contains("thornbury hemp"), "{out}");
    assert!(out.contains("dew retted"), "{out}");
    let out = ok(&[
        "fibre",
        "thornbury hemp",
        "--book",
        &example("thornbury.toml"),
    ]);
    assert!(out.contains("38 cN/tex dry"), "{out}");
    let out = ok(&["fibre", "manila", "--book", &example("thornbury.toml")]);
    assert!(out.contains("abaca"), "{out}");
    assert_eq!(run(&["fibre", "thornbury hemp"]).0, 2);
    let v: serde_json::Value =
        serde_json::from_str(&ok(&["info", &example("thornbury.toml"), "--json"])).unwrap();
    assert_eq!(v["fibres"][0]["name"], "thornbury hemp");
    let none: serde_json::Value =
        serde_json::from_str(&ok(&["info", &example("saltcote.toml"), "--json"])).unwrap();
    assert!(none["fibres"].as_array().unwrap().is_empty());
}

#[test]
fn the_fibre_list_takes_in_a_roperys_own() {
    let out = ok(&["fibres", "--book", &example("thornbury.toml")]);
    assert!(
        out.lines().nth(1).unwrap().starts_with("thornbury hemp"),
        "{out}"
    );
    assert_eq!(
        out.lines().filter(|l| l.starts_with("hemp ")).count(),
        1,
        "{out}"
    );
    let out = ok(&[
        "fibres",
        "--book",
        &example("thornbury.toml"),
        "--only",
        "synthetic",
    ]);
    assert!(!out.contains("thornbury hemp"), "{out}");
    assert_eq!(run(&["fibres", "--book", "no-such.toml"]).0, 2);
}
