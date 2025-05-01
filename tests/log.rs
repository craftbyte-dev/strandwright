use strandwright::date::Date;
use strandwright::log::{self, Verdict};

const LOG: &str = r#"
[[rope]]
id = "HT-07"
fibre = "manila"
size = "24 mm"
made = "2023-04-01"
use = "mooring"
exposure = "outdoors"
load = "2 kN"
place = "north quay"

[[rope.inspection]]
date = "2024-04-02"
wear = "3%"
note = "chafe at the fairlead"

[[rope.inspection]]
date = "2025-04-01"
wear = "7%"
broken = 4

[[rope]]
id = "FM-02"
fibre = "hemp"
size = "3 in circ"
kind = "shroud"
made = "2015-06-01"
use = "lifting"
tarred = "half"

[[rope.inspection]]
date = "2025-03-01"
rot = true
"#;

fn day(s: &str) -> Date {
    Date::parse(s).unwrap()
}

#[test]
fn a_log_reads_with_its_inspections() {
    let l = log::parse(LOG).unwrap();
    assert_eq!(l.len(), 2);
    let h = &l[0];
    assert_eq!(h.inspections.len(), 2);
    assert_eq!(h.inspections[1].broken, 4);
    assert!((h.inspections[1].wear - 0.07).abs() < 1e-12);
    assert_eq!(h.last_inspected(), Some(day("2025-04-01")));
    assert_eq!(h.place, "north quay");
    assert_eq!(l[1].use_.name, "lifting");
}

#[test]
fn a_new_inspected_rope_is_fit() {
    let l = log::parse(LOG).unwrap();
    let a = l[0].assess(day("2024-04-03")).unwrap();
    assert_eq!(a.verdict, Verdict::Fit, "{a:?}");
    assert!(a.share() > 0.8 && a.share() < 0.9, "{}", a.share());
    assert!((a.years - 1.0).abs() < 0.01);
}

#[test]
fn wear_and_age_bring_a_rope_to_be_watched() {
    let l = log::parse(LOG).unwrap();
    let a = l[0].assess(day("2025-04-02")).unwrap();
    assert_eq!(a.verdict, Verdict::Watch, "{a:?}");
    assert!(a.reasons.iter().any(|r| r.contains("worn 7%")));
}

#[test]
fn rot_condemns_a_rope() {
    let l = log::parse(LOG).unwrap();
    let a = l[1].assess(day("2025-03-02")).unwrap();
    assert_eq!(a.verdict, Verdict::Discard);
    assert!(a.reasons.iter().any(|r| r.contains("rot")));
}

#[test]
fn a_rope_never_inspected_is_watched() {
    let l = log::parse(LOG).unwrap();
    let a = l[1].assess(day("2016-01-01")).unwrap();
    assert!(a.reasons.iter().any(|r| r == "never inspected"), "{a:?}");
    assert!(a.verdict >= Verdict::Watch);
}

#[test]
fn too_little_margin_on_the_load_condemns_it() {
    let text = LOG.replace("load = \"2 kN\"", "load = \"12 kN\"");
    let l = log::parse(&text).unwrap();
    let a = l[0].assess(day("2024-04-03")).unwrap();
    assert_eq!(a.verdict, Verdict::Discard);
    assert!(a.reasons.iter().any(|r| r.contains("factor")));
}

#[test]
fn bad_logs_are_refused() {
    assert!(log::parse("[[rope]]\nid = \"A\"\nfibre = \"hemp\"\nsize = \"10 mm\"\nmade = \"2025-01-01\"\ncolour = \"red\"\n").is_err());
    let before = "[[rope]]\nid = \"A\"\nfibre = \"hemp\"\nsize = \"10 mm\"\nmade = \"2025-01-01\"\n[[rope.inspection]]\ndate = \"2024-01-01\"\n";
    assert!(log::parse(before)
        .unwrap_err()
        .to_string()
        .contains("before it was made"));
    let twice = "[[rope]]\nid = \"A\"\nfibre = \"hemp\"\nsize = \"10 mm\"\nmade = \"2025-01-01\"\n[[rope]]\nid = \"A\"\nfibre = \"hemp\"\nsize = \"10 mm\"\nmade = \"2025-01-01\"\n";
    assert!(log::parse(twice).unwrap_err().to_string().contains("twice"));
    let wear = "[[rope]]\nid = \"A\"\nfibre = \"hemp\"\nsize = \"10 mm\"\nmade = \"2025-01-01\"\n[[rope.inspection]]\ndate = \"2025-02-01\"\nwear = \"lots\"\n";
    assert!(log::parse(wear).is_err());
    assert!(log::read(std::path::Path::new("no/such/log.toml")).is_err());
    assert!(log::parse("").unwrap().is_empty());
}

#[test]
fn verdicts_order_by_severity() {
    assert!(Verdict::Discard > Verdict::Watch && Verdict::Watch > Verdict::Fit);
    assert_eq!(Verdict::Watch.word(), "watch");
}
