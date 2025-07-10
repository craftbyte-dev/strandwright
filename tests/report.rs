mod common;

fn example(name: &str) -> String {
    format!("{}/examples/{name}", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn the_report_has_every_section() {
    let out = common::ok(&["report", &example("brackenholme.toml")]);
    for heading in [
        "# Brackenholme Ropery: order book",
        "## Orders",
        "## How each rope is made",
        "## Runs of the walk",
        "## Fibre",
        "## Schedule",
        "## Costs, in GBP",
        "## Check",
    ] {
        assert!(out.contains(heading), "{heading}: {out}");
    }
    assert!(out.contains("### BH-102 for Furnace Mill Museum"), "{out}");
    assert!(out.contains("yarn half tarred"), "{out}");
    assert!(out.contains("ends: eye splice and back splice"), "{out}");
    assert!(out.contains("warning BH-102"), "{out}");
}

#[test]
fn tables_are_well_formed() {
    let out = common::ok(&["report", &example("saltcote.toml")]);
    for line in out.lines().filter(|l| l.starts_with('|')) {
        assert!(line.ends_with('|'), "{line}");
    }
    let orders = out.split("## Orders").nth(1).unwrap();
    let head = orders.lines().find(|l| l.starts_with('|')).unwrap();
    let cols = head.matches('|').count();
    for line in orders
        .lines()
        .skip_while(|l| !l.starts_with('|'))
        .take_while(|l| l.starts_with('|'))
    {
        assert_eq!(line.matches('|').count(), cols, "{line}");
    }
}

#[test]
fn the_report_goes_to_a_file() {
    let dir = std::env::temp_dir().join(format!("strandwright-report-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("book.md");
    let out = common::ok(&[
        "report",
        &example("saltcote.toml"),
        "--output",
        path.to_str().unwrap(),
    ]);
    assert!(out.contains("report on 3 orders"), "{out}");
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.starts_with("# Saltcote Cordage"));
    let bad = dir.join("missing").join("x.md");
    assert_eq!(
        common::run(&[
            "report",
            &example("saltcote.toml"),
            "--output",
            bad.to_str().unwrap()
        ])
        .0,
        2
    );
}

#[test]
fn the_report_links_a_drawing_for_every_order() {
    let dir = std::env::temp_dir().join(format!(
        "strandwright-report-drawings-{}",
        std::process::id()
    ));
    let out_md =
        std::env::temp_dir().join(format!("strandwright-report-{}.md", std::process::id()));
    common::ok(&[
        "report",
        &example("wrenhaven.toml"),
        "--drawings",
        dir.to_str().unwrap(),
        "--output",
        out_md.to_str().unwrap(),
    ]);
    let text = std::fs::read_to_string(&out_md).unwrap();
    for id in ["MR-1", "MR-2", "MR-3", "MR-4"] {
        assert!(
            text.contains(&format!("![{id} cut square]({id}.svg)")),
            "{id}: {text}"
        );
        let svg = std::fs::read_to_string(dir.join(format!("{id}.svg"))).unwrap();
        assert!(svg.contains(&format!("for {id}")), "{svg}");
    }
    let plain = common::ok(&["report", &example("wrenhaven.toml")]);
    assert!(!plain.contains("cut square]("), "{plain}");
}

#[test]
fn the_report_links_the_walk_and_the_schedule_too() {
    let dir = std::env::temp_dir().join(format!("strandwright-report-more-{}", std::process::id()));
    let out = common::ok(&[
        "report",
        &example("brackenholme.toml"),
        "--drawings",
        dir.to_str().unwrap(),
    ]);
    assert!(
        out.contains("![the runs along the walk](walk.svg)"),
        "{out}"
    );
    assert!(out.contains("![the schedule](schedule.svg)"), "{out}");
    assert!(std::fs::read_to_string(dir.join("walk.svg"))
        .unwrap()
        .contains("foot of the walk"));
    assert!(std::fs::read_to_string(dir.join("schedule.svg"))
        .unwrap()
        .contains("day 1"));
    // a book with no start has no schedule to draw
    let plain = dir.join("nostart.toml");
    std::fs::write(&plain, "[ropery]\nname = \"R\"\nwalk = \"300 m\"\n[[order]]\nid = \"A\"\ncustomer = \"c\"\nfibre = \"hemp\"\nsize = \"16 mm\"\nlength = \"20 m\"\n").unwrap();
    let out = common::ok(&[
        "report",
        plain.to_str().unwrap(),
        "--drawings",
        dir.join("plain").to_str().unwrap(),
    ]);
    assert!(
        out.contains("walk.svg") && !out.contains("schedule.svg"),
        "{out}"
    );
}
