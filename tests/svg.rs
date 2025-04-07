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
