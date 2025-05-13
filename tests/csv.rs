mod common;

use strandwright::csv;

#[test]
fn cells_are_quoted_only_when_they_must_be() {
    assert_eq!(csv::cell("plain"), "plain");
    assert_eq!(csv::cell("a, b"), "\"a, b\"");
    assert_eq!(csv::cell("say \"hard\""), "\"say \"\"hard\"\"\"");
    assert_eq!(csv::cell("two\nlines"), "\"two\nlines\"");
}

#[test]
fn a_table_has_a_header_and_even_rows() {
    let t = csv::table(&["a", "b"], &[vec!["1".into(), "2".into()]]).unwrap();
    assert_eq!(t, "a,b\n1,2\n");
    assert!(csv::table(&["a", "b"], &[vec!["1".into()]]).is_err());
}

fn example(name: &str) -> String {
    format!("{}/examples/{name}", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn plan_and_schedule_write_csv() {
    let dir = std::env::temp_dir().join(format!("strandwright-csv-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let runs = dir.join("runs.csv");
    let out = common::ok(&[
        "plan",
        &example("brackenholme.toml"),
        "--csv",
        runs.to_str().unwrap(),
    ]);
    assert!(out.contains("runs written to"), "{out}");
    let text = std::fs::read_to_string(&runs).unwrap();
    let mut lines = text.lines();
    assert_eq!(
        lines.next().unwrap(),
        "run,order,rope,fibre,diameter_m,cut_m,drawn_m"
    );
    // one line for every rope ordered
    assert_eq!(lines.count(), 2 + 1 + 3 + 4 + 1);
    let sched = dir.join("schedule.csv");
    common::ok(&[
        "schedule",
        &example("brackenholme.toml"),
        "--csv",
        sched.to_str().unwrap(),
    ]);
    let text = std::fs::read_to_string(&sched).unwrap();
    assert!(text.starts_with("run,orders,spinning_h"), "{text}");
    assert_eq!(text.lines().count(), 8);
    let bad = dir.join("none").join("x.csv");
    assert_eq!(
        common::run(&[
            "plan",
            &example("saltcote.toml"),
            "--csv",
            bad.to_str().unwrap()
        ])
        .0,
        2
    );
}
