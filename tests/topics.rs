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

#[test]
fn topics_are_searched_by_a_word() {
    let hits = topics::search("sledge");
    let names: Vec<&str> = hits.iter().map(|(t, _)| t.name).collect();
    assert!(
        names.contains(&"fore-turn") && names.contains(&"top"),
        "{names:?}"
    );
    for (_, sentence) in &hits {
        assert!(
            sentence.to_ascii_lowercase().contains("sledge"),
            "{sentence}"
        );
    }
    assert!(topics::search("submarine").is_empty());
    // a word in a summary is found as well as one in the text
    let hits = topics::search("endless");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].0.name, "grommet");
    assert!(topics::search("  ").is_empty());
    let out = common::ok(&["explain", "--find", "Tar"]);
    assert!(out.lines().any(|l| l.starts_with("tar: ")), "{out}");
    let out = common::ok(&["explain", "--find", "submarine"]);
    assert!(out.contains("no topic mentions"), "{out}");
}
