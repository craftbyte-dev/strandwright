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
    assert!(out.contains("540 MPa"), "{out}");
    assert!(out.contains("2.00 m staple"), "{out}");
    assert!(out.contains("hard fibres"), "{out}");
    let out = ok(&["fibre", "dyneema"]);
    assert!(out.contains("continuous filament"), "{out}");
    let (code, out) = run(&["fibre", "manilla"]);
    assert_eq!(code, 2);
    assert!(out.contains("did you mean manila"), "{out}");
}

#[test]
fn yarn_defaults_to_its_strongest_twist() {
    let out = ok(&["yarn", "--fibre", "manila", "--count", "3600 tex"]);
    let angle = common::number_after(&out, "surface angle");
    assert!((8.0..20.0).contains(&angle), "{out}");
    assert!(out.contains("fibres gripped"), "{out}");
    assert!(out.contains("strongest at"), "{out}");
}

#[test]
fn yarn_twist_three_ways_agree() {
    let by_angle = ok(&[
        "yarn",
        "--fibre",
        "hemp",
        "--count",
        "300 ft/lb",
        "--angle",
        "15",
    ]);
    let twist = common::number_after(&by_angle, "twist");
    let by_twist = ok(&[
        "yarn",
        "--fibre",
        "hemp",
        "--count",
        "300 ft/lb",
        "--twist",
        &format!("{twist} tpm"),
    ]);
    let a = common::number_after(&by_twist, "surface angle");
    assert!((a - 15.0).abs() < 0.11, "{by_twist}");
    let factor = common::number_after(&by_angle, "twist factor");
    let by_factor = ok(&[
        "yarn",
        "--fibre",
        "hemp",
        "--count",
        "300 ft/lb",
        "--factor",
        &factor.to_string(),
    ]);
    let a = common::number_after(&by_factor, "surface angle");
    assert!((a - 15.0).abs() < 0.11, "{by_factor}");
}

#[test]
fn a_filament_yarn_says_it_cannot_slip() {
    let out = ok(&[
        "yarn",
        "--fibre",
        "polyester",
        "--count",
        "1100 dtex",
        "--twist",
        "60 tpm",
    ]);
    assert!(out.contains("a filament cannot slip"), "{out}");
    assert!(!out.contains("fibres gripped"), "{out}");
}

#[test]
fn yarn_curve_rises_then_falls() {
    let out = ok(&["yarn", "--fibre", "sisal", "--count", "4 ktex", "--curve"]);
    let rows: Vec<&str> = out
        .lines()
        .skip_while(|l| !l.starts_with("twist  "))
        .collect();
    assert_eq!(rows.len(), 14, "{out}");
    assert!(rows[1].contains(" 0.0%"), "{out}");
}

#[test]
fn yarn_refuses_bad_input() {
    assert_eq!(run(&["yarn", "--fibre", "silk", "--count", "3 tex"]).0, 2);
    assert_eq!(run(&["yarn", "--fibre", "hemp", "--count", "3 kg"]).0, 2);
    assert_eq!(
        run(&["yarn", "--fibre", "hemp", "--count", "3 tex", "--angle", "95"]).0,
        2
    );
    assert_eq!(
        run(&[
            "yarn",
            "--fibre",
            "hemp",
            "--count",
            "3 tex",
            "--packing",
            "2"
        ])
        .0,
        2
    );
    let (code, _) = run(&[
        "yarn", "--fibre", "hemp", "--count", "3 tex", "--angle", "9", "--twist", "4 tpm",
    ]);
    assert_eq!(code, 2);
}

#[test]
fn degrees_read_bare_or_marked() {
    use strandwright::units::degrees;
    assert!((degrees("30").unwrap() - 30f64.to_radians()).abs() < 1e-15);
    assert!((degrees("30 deg").unwrap() - 30f64.to_radians()).abs() < 1e-15);
    assert!((degrees(" 12.5 degrees ").unwrap() - 12.5f64.to_radians()).abs() < 1e-15);
    assert!(degrees("north").is_err());
    assert!(degrees("1000").is_err());
}

#[test]
fn measure_reads_a_rope_by_lay_or_by_count() {
    let a = ok(&["measure", "--size", "24 mm", "--lay", "72 mm"]);
    let b = ok(&[
        "measure", "--size", "24 mm", "--lays", "10", "--over", "720 mm",
    ]);
    assert_eq!(a, b);
    let angle = common::number_after(&a, "lay angle");
    assert!((25.0..40.0).contains(&angle), "{a}");
    assert!(a.contains("laid:"), "{a}");
    assert!(a.contains("3.00 diameters"), "{a}");
}

#[test]
fn measure_takes_a_girth_and_four_strands() {
    let out = ok(&[
        "--imperial",
        "measure",
        "--size",
        "3 in circ",
        "--lay",
        "2.5 in",
        "--strands",
        "4",
    ]);
    assert!(out.contains("3.00 in circ, 4 strands"), "{out}");
}

#[test]
fn measure_needs_a_lay() {
    let (code, out) = run(&["measure", "--size", "24 mm"]);
    assert_eq!(code, 2);
    assert!(out.contains("--lays"), "{out}");
    assert_eq!(run(&["measure", "--size", "24 mm", "--lays", "3"]).0, 2);
    assert_eq!(run(&["measure", "--size", "24 mm", "--lay", "10 mm"]).0, 2);
}

#[test]
fn design_sets_up_a_manila_hawser() {
    let out = ok(&["design", "--fibre", "manila", "--size", "24 mm"]);
    assert!(
        out.contains("hawser laid, Z (right hand); yarn Z, strand S, rope Z"),
        "{out}"
    );
    assert!(out.contains("yarns a strand:"), "{out}");
    assert!(out.contains("plate rings 1 + "), "{out}");
    let kg = common::number_after(&out, "weight");
    assert!((32.0..42.0).contains(&kg), "{out}");
    assert!(out.contains("unlays under load"), "{out}");
    assert!(out.contains("looks:"), "{out}");
}

#[test]
fn design_with_a_drilled_plate_keeps_the_yarns() {
    let out = ok(&[
        "design",
        "--fibre",
        "hemp",
        "--size",
        "3 in circ",
        "--yarns",
        "25",
    ]);
    assert!(out.contains("yarns a strand: 25 "), "{out}");
    assert!(
        out.contains("comes out +0.0%") || out.contains("comes out -0.0%"),
        "{out}"
    );
}

#[test]
fn design_shroud_cable_and_left_hand() {
    let out = ok(&[
        "design", "--fibre", "manila", "--size", "30 mm", "--kind", "shroud",
    ]);
    assert!(out.contains("heart:"), "{out}");
    let out = ok(&[
        "design", "--fibre", "manila", "--size", "60 mm", "--kind", "cable",
    ]);
    assert!(
        out.contains("hawsers:") && out.contains(" 3 of 30"),
        "{out}"
    );
    assert!(out.contains("4500 tex"), "{out}");
    assert!(out.contains("cable laid, S (left hand)"), "{out}");
    let out = ok(&[
        "design", "--fibre", "nylon", "--size", "16 mm", "--lay", "left",
    ]);
    assert!(
        out.contains("hawser laid, S (left hand); yarn S, strand Z, rope S"),
        "{out}"
    );
}

#[test]
fn design_in_imperial_gives_girth_and_pounds() {
    let out = ok(&[
        "--imperial",
        "design",
        "--fibre",
        "manila",
        "--size",
        "3 in circ",
        "--hardness",
        "hard",
    ]);
    assert!(out.contains(" in circ manila"), "{out}");
    assert!(out.contains(" lb a 100 m"), "{out}");
    assert!(
        out.contains("hardness:      hard")
            || out.contains("hardness: hard")
            || out.contains("hard\n"),
        "{out}"
    );
}

#[test]
fn design_refuses_bad_orders() {
    assert_eq!(run(&["design", "--fibre", "manila", "--size", "24"]).0, 2);
    assert_eq!(
        run(&["design", "--fibre", "manila", "--size", "24 mm", "--kind", "braid"]).0,
        2
    );
    assert_eq!(
        run(&[
            "design",
            "--fibre",
            "manila",
            "--size",
            "24 mm",
            "--hardness",
            "mushy"
        ])
        .0,
        2
    );
    assert_eq!(
        run(&["design", "--fibre", "manila", "--size", "24 mm", "--yarns", "0"]).0,
        2
    );
    assert_eq!(
        run(&["design", "--fibre", "manila", "--size", "24 mm", "--lay", "up"]).0,
        2
    );
    assert_eq!(run(&["design", "--fibre", "manila", "--size", "2 m"]).0, 2);
}

#[test]
fn walk_shows_what_a_walk_makes() {
    let out = ok(&[
        "walk", "--fibre", "hemp", "--size", "24 mm", "--walk", "1000 ft",
    ]);
    let made = common::number_after(&out, "rope made");
    assert!((200.0..250.0).contains(&made), "{out}");
    assert!(out.contains("yarns drawn out:"), "{out}");
    assert!(out.contains("spinning waste 10%"), "{out}");
}

#[test]
fn walk_for_a_length_round_trips() {
    let out = ok(&[
        "walk", "--fibre", "manila", "--size", "24 mm", "--length", "220 m",
    ]);
    let walk_m: f64 = out
        .lines()
        .find(|l| l.starts_with("walk:"))
        .and_then(|l| l.split('(').nth(1))
        .and_then(|t| t.split(' ').next())
        .unwrap()
        .parse()
        .unwrap();
    let back = ok(&[
        "walk",
        "--fibre",
        "manila",
        "--size",
        "24 mm",
        "--walk",
        &format!("{walk_m} m"),
    ]);
    let made: f64 = back
        .lines()
        .find(|l| l.starts_with("rope made:"))
        .and_then(|l| l.split('(').nth(1))
        .and_then(|t| t.split(' ').next())
        .unwrap()
        .parse()
        .unwrap();
    assert!((made - 220.0).abs() < 0.1, "{back}");
}

#[test]
fn walk_needs_a_walk_or_a_length() {
    let (code, out) = run(&["walk", "--fibre", "manila", "--size", "24 mm"]);
    assert_eq!(code, 2);
    assert!(out.contains("--walk"), "{out}");
    assert_eq!(
        run(&["walk", "--fibre", "manila", "--size", "24 mm", "--walk", "2 m"]).0,
        2
    );
    let out = ok(&[
        "--imperial",
        "walk",
        "--fibre",
        "polyester",
        "--size",
        "2 in circ",
        "--length",
        "120 fathom",
    ]);
    assert!(out.contains("120.0 fathom"), "{out}");
    assert!(out.contains("spinning waste 2%"), "{out}");
}

#[test]
fn hooks_counts_the_turns() {
    let out = ok(&[
        "hooks", "--fibre", "manila", "--size", "24 mm", "--walk", "300 m",
    ]);
    assert!(out.contains("forming hooks:"), "{out}");
    assert!(out.contains("after-turn:"), "{out}");
    let laying = common::number_after(&out, "laying hook");
    let after: f64 = out
        .lines()
        .find(|l| l.starts_with("after-turn:"))
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(laying, after, "{out}");
    let minutes = common::number_after(&out, "time");
    assert!(minutes > 10.0 && minutes < 400.0, "{out}");
}

#[test]
fn hooks_harden_first_and_crank() {
    let out = ok(&[
        "hooks", "--fibre", "hemp", "--size", "20 mm", "--length", "100 m", "--method", "harden",
        "--ratio", "4",
    ]);
    assert!(out.contains("hardening:"), "{out}");
    assert!(out.contains("crank:"), "{out}");
    assert!(!out.contains("after-turn:"), "{out}");
}

#[test]
fn hooks_lay_a_cable_twice() {
    let out = ok(&[
        "hooks", "--fibre", "manila", "--size", "60 mm", "--kind", "cable", "--length", "100 m",
    ]);
    assert!(out.contains("each hawser"), "{out}");
    assert!(out.contains("cable:"), "{out}");
    let made: f64 = out
        .lines()
        .find(|l| l.starts_with("cable:"))
        .unwrap()
        .split("make ")
        .nth(1)
        .unwrap()
        .split(' ')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!((made - 100.0).abs() < 0.1, "{out}");
}

#[test]
fn hooks_refuse_bad_settings() {
    assert_eq!(run(&["hooks", "--fibre", "manila", "--size", "24 mm"]).0, 2);
    let base = [
        "hooks", "--fibre", "manila", "--size", "24 mm", "--walk", "300 m",
    ];
    let with = |extra: &[&str]| {
        let mut v: Vec<&str> = base.to_vec();
        v.extend_from_slice(extra);
        run(&v).0
    };
    assert_eq!(with(&["--method", "spin"]), 2);
    assert_eq!(with(&["--forming", "0 rpm"]), 2);
    assert_eq!(with(&["--ratio", "0"]), 2);
}

#[test]
fn strength_builds_up_and_takes_the_lower() {
    let out = ok(&["strength", "--fibre", "manila", "--size", "24 mm"]);
    assert!(out.contains("yarns pulled straight"), "{out}");
    assert!(out.contains("strands lie at an angle in the rope"), "{out}");
    assert!(!out.contains("hawsers lie"), "{out}");
    assert!(out.contains("tables give:"), "{out}");
    assert!(out.contains("old girth rule:"), "{out}");
    assert!(out.contains("taken as:"), "{out}");
    for u in ["mooring", "static", "towing", "lifting", "shock", "people"] {
        assert!(out.lines().any(|l| l.starts_with(u)), "{u}: {out}");
    }
}

#[test]
fn strength_in_a_condition_through_a_knot() {
    let out = ok(&[
        "strength",
        "--fibre",
        "hemp",
        "--size",
        "3 in circ",
        "--wet",
        "--tarred",
        "--years",
        "4",
        "--exposure",
        "outdoors",
        "--end",
        "bowline",
        "--use",
        "lifting",
    ]);
    assert!(out.contains("through a bowline"), "{out}");
    assert!(out.contains("tarred"), "{out}");
    assert!(out.contains("4.0 years outdoors"), "{out}");
    assert!(out.contains("breaks at"), "{out}");
    assert_eq!(
        out.lines().filter(|l| l.starts_with("lifting")).count(),
        1,
        "{out}"
    );
    assert!(!out.lines().any(|l| l.starts_with("mooring")), "{out}");
}

#[test]
fn strength_of_a_synthetic_has_no_old_rule() {
    let out = ok(&["strength", "--fibre", "nylon", "--size", "16 mm"]);
    assert!(!out.contains("old girth rule"), "{out}");
    assert_eq!(
        run(&["strength", "--fibre", "nylon", "--size", "16 mm", "--tarred"]).0,
        2
    );
    assert_eq!(
        run(&["strength", "--fibre", "nylon", "--size", "16 mm", "--end", "granny"]).0,
        2
    );
    assert_eq!(
        run(&["strength", "--fibre", "nylon", "--size", "16 mm", "--use", "fun"]).0,
        2
    );
    assert_eq!(
        run(&[
            "strength",
            "--fibre",
            "nylon",
            "--size",
            "16 mm",
            "--exposure",
            "moon"
        ])
        .0,
        2
    );
}

#[test]
fn a_cable_shows_its_extra_step() {
    let out = ok(&[
        "strength", "--fibre", "manila", "--size", "60 mm", "--kind", "cable",
    ]);
    assert!(
        out.contains("hawsers lie at an angle in the cable"),
        "{out}"
    );
}

#[test]
fn knots_lists_ends_and_uses() {
    let out = ok(&["knots"]);
    assert!(out.contains("bowline"), "{out}");
    assert!(out.contains("eye splice with thimble"), "{out}");
    assert!(out.contains("people"), "{out}");
}

#[test]
fn size_picks_a_stock_rope() {
    let out = ok(&[
        "size",
        "--fibre",
        "manila",
        "--load",
        "5 kN",
        "--use",
        "lifting",
        "--end",
        "eye splice",
    ]);
    assert!(out.contains("through an eye splice"), "{out}");
    assert!(out.contains("chosen"), "{out}");
    assert!(out.contains("too weak"), "{out}");
    let out = ok(&["--imperial", "size", "--fibre", "hemp", "--load", "500 lbf"]);
    assert!(
        out.contains(" in circ hemp hawser carries 500 lbf for static"),
        "{out}"
    );
    assert_eq!(run(&["size", "--fibre", "coir", "--load", "5 MN"]).0, 2);
    assert_eq!(
        run(&["size", "--fibre", "coir", "--load", "5000 kN", "--use", "people"]).0,
        2
    );
}

#[test]
fn articles_follow_the_sound() {
    use strandwright::cli::with_article;
    assert_eq!(with_article("eye splice"), "an eye splice");
    assert_eq!(with_article("bowline"), "a bowline");
}

#[test]
fn stretch_tables_the_curve() {
    let out = ok(&["stretch", "--fibre", "nylon", "--size", "16 mm"]);
    assert!(out.contains("breaks at:"), "{out}");
    assert!(out.contains("energy to break:"), "{out}");
    let rows = out
        .lines()
        .filter(|l| l.contains("%") && l.contains("/%"))
        .count();
    assert_eq!(rows, 10, "{out}");
}

#[test]
fn stretch_under_one_load() {
    let out = ok(&[
        "stretch", "--fibre", "manila", "--size", "24 mm", "--length", "20 m", "--load", "5 kN",
    ]);
    assert!(out.contains("stretches:"), "{out}");
    assert!(out.contains("stays stretched:"), "{out}");
    assert!(out.contains("first stretch kept: 50%"), "{out}");
    assert_eq!(
        run(&["stretch", "--fibre", "manila", "--size", "24 mm", "--load", "500 kN"]).0,
        2
    );
}

#[test]
fn stretch_catches_a_fall_or_breaks() {
    let out = ok(&[
        "stretch", "--fibre", "nylon", "--size", "12 mm", "--length", "20 m", "--drop", "80 kg",
        "--fall", "2 m",
    ]);
    assert!(out.contains("is caught at"), "{out}");
    let out = ok(&[
        "stretch", "--fibre", "hmpe", "--size", "6 mm", "--length", "0.5 m", "--drop", "500 kg",
        "--fall", "5 m",
    ]);
    assert!(out.contains("breaks the rope"), "{out}");
    assert_eq!(
        run(&["stretch", "--fibre", "nylon", "--size", "12 mm", "--drop", "80 kg"]).0,
        2
    );
}

#[test]
fn splice_an_eye_and_cut_the_rope() {
    let out = ok(&[
        "splice",
        "--fibre",
        "manila",
        "--size",
        "24 mm",
        "--ends",
        "eye,back",
        "--eye",
        "300 mm",
        "--finished",
        "10 m",
    ]);
    assert!(out.contains("3 full tucks"), "{out}");
    assert!(out.contains("eye splice of"), "{out}");
    assert!(out.contains("back splice"), "{out}");
    assert!(out.contains("90%"), "{out}");
    assert!(out.contains("cut "), "{out}");
}

#[test]
fn splice_round_a_thimble_in_nylon() {
    let out = ok(&[
        "splice",
        "--fibre",
        "nylon",
        "--size",
        "16 mm",
        "--thimble",
        "40 mm",
    ]);
    assert!(out.contains("5 full tucks"), "{out}");
}

#[test]
fn splice_refuses_what_it_cannot_do() {
    let base = ["splice", "--fibre", "manila", "--size", "24 mm"];
    let with = |extra: &[&str]| {
        let mut v: Vec<&str> = base.to_vec();
        v.extend_from_slice(extra);
        run(&v)
    };
    let (code, out) = with(&[]);
    assert_eq!(code, 2);
    assert!(out.contains("--eye or --thimble"), "{out}");
    assert_eq!(with(&["--ends", "weave"]).0, 2);
    assert_eq!(with(&["--ends", "long,long,long"]).0, 2);
    assert_eq!(with(&["--ends", "long,short"]).0, 0);
}

#[test]
fn coil_a_standard_length() {
    let out = ok(&["coil", "--fibre", "manila", "--size", "24 mm"]);
    assert!(out.contains("120.0 m") || out.contains("219.46 m"), "{out}");
    let across = common::number_after(&out, "outside");
    assert!(across > 400.0 && across < 1200.0, "{out}");
    assert!(out.contains("weighs:"), "{out}");
    assert_eq!(
        run(&["coil", "--fibre", "manila", "--size", "24 mm", "--height", "10 mm"]).0,
        2
    );
}

#[test]
fn reel_layers_and_a_length() {
    let out = ok(&[
        "reel",
        "--fibre",
        "polyester",
        "--size",
        "16 mm",
        "--flange",
        "1 m",
        "--barrel",
        "400 mm",
        "--width",
        "600 mm",
        "--length",
        "500 m",
    ]);
    assert!(out.contains("holds "), "{out}");
    assert!(out.contains("500.00 m takes"), "{out}");
    let (code, out) = run(&[
        "reel",
        "--fibre",
        "polyester",
        "--size",
        "16 mm",
        "--flange",
        "1 m",
        "--barrel",
        "400 mm",
        "--width",
        "600 mm",
        "--length",
        "50 km",
    ]);
    assert_eq!(code, 2);
    assert!(out.contains("will not go on the reel"), "{out}");
    let (code, _) = run(&[
        "reel",
        "--fibre",
        "polyester",
        "--size",
        "16 mm",
        "--flange",
        "420 mm",
        "--barrel",
        "400 mm",
        "--width",
        "600 mm",
    ]);
    assert_eq!(code, 2);
}

#[test]
fn tar_the_yarn_for_a_coil() {
    let out = ok(&[
        "tar", "--fibre", "hemp", "--size", "24 mm", "--length", "220 m", "--level", "full",
    ]);
    assert!(out.contains("full, 18% of the yarn's weight"), "{out}");
    assert!(out.contains("strength kept: 80%"), "{out}");
    assert!(out.contains("in the kettle:"), "{out}");
    let (code, out) = run(&[
        "tar", "--fibre", "nylon", "--size", "24 mm", "--length", "220 m",
    ]);
    assert_eq!(code, 2);
    assert!(out.contains("tar is for natural fibre"), "{out}");
    assert_eq!(
        run(&["tar", "--fibre", "hemp", "--size", "24 mm", "--length", "220 m", "--ends", "0"]).0,
        2
    );
}

#[test]
fn braid_beside_a_laid_rope() {
    let out = ok(&[
        "braid",
        "--fibre",
        "polyester",
        "--size",
        "24 mm",
        "--strands",
        "8",
    ]);
    assert!(out.contains("eight strand plait"), "{out}");
    assert!(out.contains("picks:"), "{out}");
    assert!(out.contains("laid hawser:"), "{out}");
    assert!(out.contains("no torque"), "{out}");
    assert_eq!(
        run(&[
            "braid",
            "--fibre",
            "polyester",
            "--size",
            "24 mm",
            "--strands",
            "5"
        ])
        .0,
        2
    );
    assert_eq!(
        run(&[
            "braid",
            "--fibre",
            "polyester",
            "--size",
            "24 mm",
            "--angle",
            "70"
        ])
        .0,
        2
    );
}

#[test]
fn compare_every_fibre_at_a_size() {
    let out = ok(&["compare", "--size", "24 mm"]);
    assert_eq!(
        out.lines().filter(|l| l.starts_with("manila ")).count(),
        1,
        "{out}"
    );
    assert!(out.lines().any(|l| l.starts_with("hmpe")), "{out}");
    assert!(out.contains("working loads for static (factor 5)"), "{out}");
}

#[test]
fn compare_the_size_each_fibre_needs() {
    let out = ok(&["compare", "--load", "10 kN", "--use", "lifting"]);
    let row = |name: &str| {
        out.lines()
            .find(|l| l.starts_with(name))
            .unwrap()
            .to_string()
    };
    assert!(row("hmpe").contains(" mm"), "{out}");
    assert!(
        row("coir").contains("none in stock") || row("coir").contains(" mm"),
        "{out}"
    );
    assert_eq!(run(&["compare"]).0, 2);
    assert_eq!(run(&["compare", "--size", "24 mm", "--kind", "braid"]).0, 2);
}

#[test]
fn list_names_its_catalogues() {
    let out = ok(&["list"]);
    for name in [
        "constructions",
        "hardness",
        "uses",
        "splices",
        "tar",
        "sizes",
        "units",
    ] {
        assert!(out.lines().any(|l| l.starts_with(name)), "{name}: {out}");
    }
    assert_eq!(run(&["list", "colours"]).0, 2);
}

#[test]
fn every_catalogue_lists() {
    let out = ok(&["list", "constructions"]);
    assert!(out.contains("cable") && out.contains("left"), "{out}");
    let out = ok(&["list", "hardness"]);
    assert!(out.contains("37 deg"), "{out}");
    let out = ok(&["list", "splices"]);
    assert!(
        out.contains("3 tucks") && out.contains("5 tucks") && out.contains("6 tucks"),
        "{out}"
    );
    let out = ok(&["list", "tar"]);
    assert!(out.contains("18%"), "{out}");
    let out = ok(&["list", "sizes"]);
    assert!(out.starts_with("4.0 mm, 5.0 mm"), "{out}");
    let out = ok(&["--imperial", "list", "sizes"]);
    assert!(out.starts_with("0.50 in circ, 0.75 in circ"), "{out}");
    let out = ok(&["list", "units"]);
    assert!(out.contains("fathom") && out.contains("ft/lb"), "{out}");
    let out = ok(&["list", "uses"]);
    assert!(out.contains("people"), "{out}");
}

#[test]
fn design_with_its_own_angles() {
    let out = ok(&[
        "design",
        "--fibre",
        "hemp",
        "--size",
        "20 mm",
        "--lay-angle",
        "36",
        "--strand-angle",
        "38",
    ]);
    assert!(out.contains("at 36.0 deg"), "{out}");
    assert!(out.contains("yarns at 38.0 deg"), "{out}");
    assert_eq!(
        run(&[
            "design",
            "--fibre",
            "hemp",
            "--size",
            "20 mm",
            "--lay-angle",
            "80"
        ])
        .0,
        2
    );
}

#[test]
fn match_an_old_rope() {
    let out = ok(&[
        "match",
        "--fibre",
        "hemp",
        "--size",
        "3 in circ",
        "--old-lay",
        "2.4 in",
    ]);
    assert!(out.starts_with("old rope:"), "{out}");
    let lay: f64 = out
        .lines()
        .find(|l| l.starts_with("matches:"))
        .and_then(|l| l.split("lay ").nth(1))
        .and_then(|t| t.trim_end_matches('%').parse().ok())
        .unwrap();
    assert!(lay.abs() < 3.0, "{out}");
    assert!(out.contains("yarns a strand:"), "{out}");
    assert_eq!(
        run(&[
            "match",
            "--fibre",
            "hemp",
            "--size",
            "3 in circ",
            "--old-lay",
            "0.5 in"
        ])
        .0,
        2
    );
}

#[test]
fn weigh_a_coil_or_find_its_length() {
    let out = ok(&[
        "weigh",
        "--fibre",
        "manila",
        "--mass",
        "84 kg",
        "--length",
        "120 fathom",
    ]);
    assert!(out.contains("nearest stock 24.0 mm"), "{out}");
    let out = ok(&[
        "weigh", "--fibre", "manila", "--mass", "84 kg", "--size", "24 mm",
    ]);
    let held = common::number_after(&out, "holds");
    assert!((200.0..240.0).contains(&held), "{out}");
    assert_eq!(run(&["weigh", "--fibre", "manila", "--mass", "84 kg"]).0, 2);
}

#[test]
fn strength_round_a_pin() {
    let out = ok(&[
        "strength", "--fibre", "manila", "--size", "24 mm", "--pin", "96 mm", "--use", "lifting",
    ]);
    assert!(
        out.contains("bent round a 96 mm pin, 4.0 rope diameters"),
        "{out}"
    );
    assert!(out.contains("75%"), "{out}");
    let out = ok(&["explain", "bend"]);
    assert!(out.starts_with("bend: "), "{out}");
}

#[test]
fn design_compares_hardness_and_construction() {
    let out = ok(&[
        "design",
        "--fibre",
        "manila",
        "--size",
        "24 mm",
        "--compare",
        "hardness",
    ]);
    assert!(
        out.starts_with("24.0 mm manila compared by hardness"),
        "{out}"
    );
    for h in ["soft", "medium", "hard"] {
        assert!(out.lines().any(|l| l.starts_with(h)), "{h}: {out}");
    }
    let breaks = |name: &str| -> f64 {
        let line = out.lines().find(|l| l.starts_with(name)).unwrap();
        line.split_whitespace().nth(6).unwrap().parse().unwrap()
    };
    assert!(breaks("soft") >= breaks("hard"), "{out}");
    let out = ok(&[
        "design",
        "--fibre",
        "manila",
        "--size",
        "40 mm",
        "--compare",
        "kind",
    ]);
    for k in ["hawser", "shroud", "cable"] {
        assert!(out.lines().any(|l| l.starts_with(k)), "{k}: {out}");
    }
    assert_eq!(
        run(&[
            "design",
            "--fibre",
            "manila",
            "--size",
            "40 mm",
            "--compare",
            "colour"
        ])
        .0,
        2
    );
    assert_eq!(
        run(&[
            "design",
            "--fibre",
            "manila",
            "--size",
            "40 mm",
            "--compare",
            "kind",
            "--json"
        ])
        .0,
        2
    );
}

#[test]
fn yarn_with_an_uneven_count() {
    let out = ok(&[
        "yarn", "--fibre", "hemp", "--count", "3 ktex", "--cv", "10%",
    ]);
    assert!(
        out.contains("thin places:    2400 tex at 80%") || out.contains("2400 tex at 80%"),
        "{out}"
    );
    assert_eq!(
        run(&["yarn", "--fibre", "hemp", "--count", "3 ktex", "--cv", "0.1"]).0,
        2
    );
    assert_eq!(
        run(&["yarn", "--fibre", "hemp", "--count", "3 ktex", "--cv", "60%"]).0,
        2
    );
}

#[test]
fn strength_of_a_rope_of_uneven_yarn() {
    let out = ok(&[
        "strength", "--fibre", "hemp", "--size", "20 mm", "--cv", "12%", "--use", "static",
    ]);
    assert!(out.contains("yarn count varying 12%"), "{out}");
    assert!(out.contains("76%"), "{out}");
    assert_eq!(
        run(&["strength", "--fibre", "hemp", "--size", "20 mm", "--cv", "twelve"]).0,
        2
    );
}

#[test]
fn weigh_by_the_weight_of_a_length() {
    let out = ok(&["weigh", "--fibre", "manila", "--mass", "38.4 kg/100m"]);
    assert!(out.contains("nearest stock 24.0 mm"), "{out}");
    let out = ok(&[
        "--imperial",
        "weigh",
        "--fibre",
        "manila",
        "--mass",
        "0.7 lb/fathom",
    ]);
    assert!(out.contains("in circ"), "{out}");
    let (v, _) = strandwright::units::convert("1 lb/fathom", "kg/100m").unwrap();
    assert!((v - 24.8).abs() < 0.01, "{v}");
}

#[test]
fn identify_an_unknown_rope() {
    let out = ok(&[
        "identify",
        "--size",
        "20 mm",
        "--weight",
        "27 kg/100m",
        "--sinks",
    ]);
    assert!(out.starts_with("a 20.0 mm rope weighing"), "{out}");
    assert!(!out.contains("polypropylene"), "{out}");
    let out = ok(&["identify", "--size", "20 mm", "--weight", "18 kg/100m"]);
    assert!(out.contains("--floats or --sinks"), "{out}");
    assert_eq!(
        run(&["identify", "--size", "20 mm", "--weight", "18 kg"]).0,
        2
    );
}

#[test]
fn list_the_checks_rules() {
    let out = ok(&["list", "rules"]);
    assert_eq!(
        out.lines().count(),
        strandwright::check::RULES.len() + 1,
        "{out}"
    );
    assert!(out.contains("sunlight"), "{out}");
}

#[test]
fn hooks_prints_a_tally_for_the_walk() {
    let out = ok(&[
        "hooks", "--fibre", "manila", "--size", "24 mm", "--walk", "300 m", "--tally", "4",
    ]);
    assert!(out.contains("top from the sledge"), "{out}");
    assert!(out.lines().any(|l| l.starts_with("100%")), "{out}");
    assert_eq!(
        out.lines()
            .filter(|l| l.contains('%') && l.contains(" m "))
            .count(),
        5,
        "{out}"
    );
    assert_eq!(
        run(&["hooks", "--fibre", "manila", "--size", "24 mm", "--walk", "300 m", "--tally", "0"])
            .0,
        2
    );
}
