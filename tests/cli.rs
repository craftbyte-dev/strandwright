mod common;

use common::{ok, run};

#[test]
fn convert_prints_the_value_and_the_kind() {
    assert_eq!(
        ok(&["convert", "120 fathom", "m"]),
        "219.456 m    (a length)\n"
    );
    assert_eq!(
        ok(&["convert", "125 tex", "Nm"]),
        "8 Nm    (a yarn count)\n"
    );
}

#[test]
fn convert_to_every_unit_of_a_kind() {
    let out = ok(&["convert", "3600 dtex", "all"]);
    assert!(out.starts_with("3600 dtex is a yarn count\n"), "{out}");
    assert!(
        out.contains("tex       360\n") || out.contains(" 360\n"),
        "{out}"
    );
    assert!(out.contains("ft/lb"), "{out}");
    assert_eq!(run(&["convert", "3 parsecs", "all"]).0, 2);
}

#[test]
fn convert_refuses_mixed_kinds() {
    let (code, out) = run(&["convert", "3 kN", "m"]);
    assert_eq!(code, 2);
    assert!(out.contains("is a force"), "{out}");
}

#[test]
fn show_gives_every_reading() {
    let out = ok(&["show", "24 mm"]);
    assert!(out.contains("a length: 0.02 m"), "{out}");
    assert!(out.contains("as a rope's size: 24.0 mm"), "{out}");
    let out = ok(&["--imperial", "show", "24 mm"]);
    assert!(out.contains("as a rope's size: 2.97 in circ"), "{out}");
    let out = ok(&["show", "3 in circ"]);
    assert!(out.contains("a rope's size: 24.3 mm"), "{out}");
    assert_eq!(run(&["show", "nonsense"]).0, 2);
}

#[test]
fn help_and_version_exit_zero() {
    let out = ok(&["--help"]);
    assert!(out.contains("Rope making calculations"), "{out}");
    let out = ok(&["--version"]);
    assert!(out.starts_with("strandwright "), "{out}");
}

#[test]
fn an_unknown_command_is_an_error() {
    let (code, out) = run(&["splice-faster"]);
    assert_eq!(code, 2);
    assert!(out.contains("the command line"), "{out}");
}

#[test]
fn pretty_numbers() {
    use strandwright::cli::pretty;
    assert_eq!(pretty(219.456), "219.456");
    assert_eq!(pretty(8.0), "8");
    assert_eq!(pretty(0.0), "0");
    assert_eq!(pretty(1234567.0), "1234567");
    assert_eq!(pretty(0.000_012_345), "1.23450e-5");
    assert_eq!(pretty(-0.25), "-0.25");
    assert_eq!(pretty(1.0 / 3.0), "0.333333");
}

#[test]
fn tables_line_up() {
    use strandwright::table::{pairs, Table};
    let mut t = Table::new(&["fibre", "tex"]).text_columns(&[]);
    t.row(vec!["manila".into(), "3600".into()]);
    t.row(vec!["hemp".into(), "40".into()]);
    assert_eq!(t.render(), "fibre    tex\nmanila  3600\nhemp      40\n");
    assert_eq!(t.len(), 2);
    assert!(!t.is_empty());
    assert_eq!(
        pairs(&[("a", "1".into()), ("bbb", "2".into())]),
        "a:   1\nbbb: 2\n"
    );
}

#[test]
fn fibres_lists_the_catalogue() {
    let out = ok(&["fibres"]);
    assert!(out.starts_with("fibre"), "{out}");
    assert_eq!(out.lines().filter(|l| l.starts_with("manila ")).count(), 1);
    assert!(out.contains("hmpe"), "{out}");
    assert!(out.contains("density in kg/m3"), "{out}");
}

#[test]
fn fibres_sorts_and_filters() {
    let out = ok(&["fibres", "--sort", "strength"]);
    let first = out.lines().nth(1).unwrap();
    assert!(first.starts_with("hmpe"), "{out}");
    let out = ok(&["fibres", "--only", "natural", "--sort", "name"]);
    assert!(out.lines().nth(1).unwrap().starts_with("coir"), "{out}");
    assert!(!out.contains("nylon"), "{out}");
    let out = ok(&["fibres", "--sort", "density"]);
    assert!(
        out.lines().nth(1).unwrap().starts_with("polypropylene"),
        "{out}"
    );
    assert_eq!(run(&["fibres", "--sort", "colour"]).0, 2);
    assert_eq!(run(&["fibres", "--only", "mineral"]).0, 2);
}

#[test]
fn fibre_shows_one_in_full() {
    let out = ok(&["fibre", "abaca"]);
    assert!(out.starts_with("fibre:"), "{out}");
    assert!(out.contains("manila"), "{out}");
    assert!(out.contains("600 MPa"), "{out}");
    assert!(out.contains("2.00 m staple"), "{out}");
    assert!(out.contains("hard fibres"), "{out}");
    let out = ok(&["fibre", "dyneema"]);
    assert!(out.contains("continuous filament"), "{out}");
    let (code, out) = run(&["fibre", "manilla"]);
    assert_eq!(code, 2);
    assert!(out.contains("did you mean manila"), "{out}");
}
