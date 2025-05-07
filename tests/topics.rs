mod common;

use strandwright::topics;

#[test]
fn every_topic_has_a_summary_and_text() {
    let mut seen = std::collections::HashSet::new();
    for t in topics::all() {
        assert!(seen.insert(t.name), "{} twice", t.name);
        assert!(!t.summary.is_empty() && t.text.len() > 100, "{}", t.name);
        assert_eq!(t.name, t.name.to_ascii_lowercase());
    }
}

#[test]
fn topics_are_found_by_name_or_start() {
    assert_eq!(topics::find("lay").unwrap().name, "lay");
    assert_eq!(
        topics::find("Register Plate").unwrap().name,
        "register-plate"
    );
    assert_eq!(topics::find("charac").unwrap().name, "characteristic");
    // "t" begins take-up, tex, torque and tar
    assert!(topics::find("t").is_err());
    assert!(topics::find("weather").is_err());
}

#[test]
fn wrapping_keeps_lines_short_and_words_whole() {
    let text = topics::find("torque").unwrap().text;
    let wrapped = topics::wrap(text, 60);
    for line in wrapped.lines() {
        assert!(line.len() <= 60, "{line}");
    }
    let words: Vec<&str> = text.split_whitespace().collect();
    let back: Vec<&str> = wrapped.split_whitespace().collect();
    assert_eq!(words, back);
    assert_eq!(topics::wrap("", 10), "\n");
}

#[test]
fn explain_lists_and_explains() {
    let out = common::ok(&["explain"]);
    assert!(out.contains("fore-turn"), "{out}");
    assert!(out.contains("register-plate"), "{out}");
    let out = common::ok(&["explain", "after"]);
    assert!(out.starts_with("after-turn: "), "{out}");
    assert!(out.contains("forming hooks"), "{out}");
    assert_eq!(common::run(&["explain", "knitting"]).0, 2);
}
