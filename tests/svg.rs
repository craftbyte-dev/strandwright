mod common;

use strandwright::svg::{self, Chart, Drawing};

#[test]
fn a_drawing_is_a_complete_document() {
    let mut d = Drawing::new(100.0, 50.0);
    d.line(0.0, 0.0, 10.0, 10.0, "#000", 1.0);
    d.circle(5.0, 5.0, 2.5, "#fff", "#000");
    d.text(1.0, 2.0, "A & B < C", 10.0, "start");
    let s = d.finish();
    assert!(s.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"50\""));
    assert!(s.trim_end().ends_with("</svg>"));
    assert!(s.contains("A &amp; B &lt; C"));
    assert!(s.contains(r#"r="2.5""#));
}

#[test]
fn shapes_need_three_points() {
    let mut d = Drawing::new(10.0, 10.0);
    let before = d.finish();
    d.shape(&[(0.0, 0.0), (1.0, 1.0)], "#000", "none", 0.5);
    d.polygon(&[(0.0, 0.0)], "#000", "none");
    d.polyline(&[(0.0, 0.0)], "#000", 1.0);
    assert_eq!(d.finish(), before);
    d.shape(
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)],
        "#123456",
        "none",
        0.5,
    );
    let s = d.finish();
    assert!(s.contains(r#"d="M0,0 L1,0 L1,1 Z""#), "{s}");
    assert!(s.contains(r#"fill-opacity="0.5""#));
}

#[test]
fn tick_steps_are_tidy() {
    assert_eq!(svg::tick_step(10.0, 5), 2.0);
    assert_eq!(svg::tick_step(1000.0, 4), 200.0);
    assert_eq!(svg::tick_step(0.3, 6), 0.05);
    assert_eq!(svg::tick_step(0.0, 5), 1.0);
    assert_eq!(svg::tick_step(f64::NAN, 5), 1.0);
}

#[test]
fn a_chart_draws_every_series_with_a_key() {
    let mut c = Chart::new("Load", "strain", "kN");
    c.add("new", vec![(0.0, 0.0), (5.0, 10.0), (10.0, 40.0)]);
    c.add("used", vec![(0.0, 0.0), (8.0, 30.0)]);
    let s = c.render();
    assert_eq!(s.matches("<polyline").count(), 2);
    assert!(s.contains(">new<") && s.contains(">used<"));
    let empty = Chart::new("Nothing", "x", "y").render();
    assert!(empty.contains("Nothing"));
}

#[test]
fn bars_mark_missing_values() {
    let s = svg::bars(
        "Weight",
        "kg",
        &[("a".into(), Some(3.0)), ("b".into(), None)],
    );
    assert!(s.contains(">none<"), "{s}");
    assert_eq!(s.matches("<rect").count(), 2);
}

#[test]
fn stretch_draws_its_curve() {
    let dir = std::env::temp_dir().join(format!("strandwright-svg-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("curve.svg");
    let out = common::ok(&[
        "stretch",
        "--fibre",
        "nylon",
        "--size",
        "16 mm",
        "--svg",
        path.to_str().unwrap(),
    ]);
    assert!(out.contains("drawn to"), "{out}");
    let s = std::fs::read_to_string(&path).unwrap();
    assert!(s.contains(" mm nylon hawser"), "{s}");
    assert!(s.contains("<polyline"));
    let bad = dir.join("no-such-dir").join("x.svg");
    let (code, out) = common::run(&[
        "stretch",
        "--fibre",
        "nylon",
        "--size",
        "16 mm",
        "--svg",
        bad.to_str().unwrap(),
    ]);
    assert_eq!(code, 2);
    assert!(out.contains("x.svg"), "{out}");
}

fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("strandwright-svg-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

#[test]
fn a_hawser_section_shows_three_strands_of_yarns() {
    let path = temp("hawser.svg");
    common::ok(&[
        "draw",
        "--fibre",
        "manila",
        "--size",
        "24 mm",
        "--svg",
        path.to_str().unwrap(),
    ]);
    let s = std::fs::read_to_string(&path).unwrap();
    let yarns: usize = s.matches("#e3cf9f").count();
    let strands: usize = s.matches("#f4ead2").count();
    assert_eq!(strands, 3, "{s}");
    assert_eq!(yarns % 3, 0);
    assert!(yarns >= 60, "{yarns}");
    assert!(s.contains("cut square"));
}

#[test]
fn a_shroud_has_a_heart_and_a_cable_nine_strands() {
    let path = temp("shroud.svg");
    common::ok(&[
        "draw",
        "--fibre",
        "hemp",
        "--size",
        "30 mm",
        "--kind",
        "shroud",
        "--svg",
        path.to_str().unwrap(),
    ]);
    let s = std::fs::read_to_string(&path).unwrap();
    assert_eq!(s.matches("#d9c7a3").count(), 1);
    assert_eq!(s.matches("#f4ead2").count(), 4);
    let path = temp("cable.svg");
    common::ok(&[
        "draw",
        "--fibre",
        "manila",
        "--size",
        "60 mm",
        "--kind",
        "cable",
        "--svg",
        path.to_str().unwrap(),
    ]);
    let s = std::fs::read_to_string(&path).unwrap();
    assert_eq!(s.matches("#f4ead2").count(), 9);
}

#[test]
fn the_plate_has_a_hole_for_every_yarn() {
    let path = temp("plate.svg");
    common::ok(&[
        "draw",
        "--fibre",
        "manila",
        "--size",
        "24 mm",
        "--yarns",
        "19",
        "--view",
        "plate",
        "--svg",
        path.to_str().unwrap(),
    ]);
    let s = std::fs::read_to_string(&path).unwrap();
    assert_eq!(s.matches(r##"fill="#333333""##).count(), 19, "{s}");
    assert!(s.contains("19 yarns a strand"));
    assert_eq!(
        common::run(&[
            "draw",
            "--fibre",
            "manila",
            "--size",
            "24 mm",
            "--view",
            "top",
            "--svg",
            path.to_str().unwrap()
        ])
        .0,
        2
    );
}

#[test]
fn a_side_view_paints_every_strand_and_a_ruler() {
    let path = temp("side.svg");
    common::ok(&[
        "draw",
        "--fibre",
        "manila",
        "--size",
        "24 mm",
        "--view",
        "side",
        "--lays",
        "2",
        "--svg",
        path.to_str().unwrap(),
    ]);
    let s = std::fs::read_to_string(&path).unwrap();
    assert_eq!(s.matches("<path").count(), 3 * 240);
    assert!(s.contains("one lay"));
    assert!(s.contains("yarn Z, strand S, rope Z"));
}

#[test]
fn left_and_right_lay_slope_opposite_ways() {
    use strandwright::construction::{Construction, Kind};
    use strandwright::rope::{Angles, Rope};
    use strandwright::yarn::Hand;
    let mut r = Rope::new(
        Construction::usual(Kind::Hawser),
        strandwright::fibre::named("hemp").unwrap(),
        3000.0,
        20,
        Angles::degrees(13.0, 30.0, 32.0, 28.0),
    )
    .unwrap();
    let right = strandwright::drawings::side(&r, 1.0, "r").unwrap();
    r.construction.lay = Hand::S;
    let left = strandwright::drawings::side(&r, 1.0, "r").unwrap();
    assert_ne!(right, left);
}

#[test]
fn the_schedule_draws_a_bar_for_every_run() {
    let path = temp("schedule.svg");
    let book = format!("{}/examples/brackenholme.toml", env!("CARGO_MANIFEST_DIR"));
    common::ok(&["schedule", &book, "--svg", path.to_str().unwrap()]);
    let s = std::fs::read_to_string(&path).unwrap();
    assert_eq!(s.matches(">run ").count(), 7, "{s}");
    assert!(s.contains("day 1"));
    assert!(!s.contains("#b03030"), "nothing is late");
    let late = temp("late.svg");
    let (code, _) = common::run(&[
        "schedule",
        &book,
        "--from",
        "2025-09-01",
        "--svg",
        late.to_str().unwrap(),
    ]);
    assert_eq!(code, 3);
    assert!(std::fs::read_to_string(&late).unwrap().contains("#b03030"));
}

#[test]
fn a_chart_with_no_bars_still_draws() {
    let s = strandwright::drawings::schedule_chart("empty", &[], 8.0);
    assert!(s.contains("empty") && s.contains("day 1"));
}

#[test]
fn the_walk_layout_shows_every_rope() {
    let path = temp("walk.svg");
    let book = format!("{}/examples/brackenholme.toml", env!("CARGO_MANIFEST_DIR"));
    common::ok(&["plan", &book, "--svg", path.to_str().unwrap()]);
    let s = std::fs::read_to_string(&path).unwrap();
    assert!(s.contains("foot of the walk"));
    assert!(s.contains(">BH-104/3<"), "{s}");
    assert!(!s.contains("#b03030"));
    let dir = std::env::temp_dir().join(format!("strandwright-walk-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let long = dir.join("long.toml");
    std::fs::write(&long, "[ropery]\nname = \"R\"\nwalk = \"100 m\"\n[[order]]\nid = \"L1\"\ncustomer = \"c\"\nfibre = \"hemp\"\nsize = \"16 mm\"\nlength = \"200 m\"\n").unwrap();
    let red = temp("walk-long.svg");
    let (code, _) = common::run(&[
        "plan",
        long.to_str().unwrap(),
        "--svg",
        red.to_str().unwrap(),
    ]);
    assert_eq!(code, 3);
    assert!(std::fs::read_to_string(&red).unwrap().contains("#b03030"));
}

#[test]
fn breaks_draws_a_weibull_plot() {
    let path = temp("weibull.svg");
    let record = format!(
        "{}/examples/brackenholme-breaks.csv",
        env!("CARGO_MANIFEST_DIR")
    );
    common::ok(&["breaks", &record, "--svg", path.to_str().unwrap()]);
    let s = std::fs::read_to_string(&path).unwrap();
    assert!(s.contains(">breaks<") && s.contains(">fit<"), "{s}");
}

#[test]
fn a_coil_is_drawn_ring_by_ring() {
    let path = temp("coil.svg");
    common::ok(&[
        "coil",
        "--fibre",
        "manila",
        "--size",
        "24 mm",
        "--svg",
        path.to_str().unwrap(),
    ]);
    let s = std::fs::read_to_string(&path).unwrap();
    assert!(s.matches("#c8b080").count() >= 5, "{s}");
    assert!(s.contains("mm inside"));
}
