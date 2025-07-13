mod common;

use strandwright::cli::{command_names, words, EXAMPLES};

#[test]
fn every_command_has_one_example() {
    let mut names = command_names();
    names.sort();
    let mut with: Vec<String> = EXAMPLES.iter().map(|(n, _)| n.to_string()).collect();
    with.sort();
    assert_eq!(names, with);
    for (name, args) in EXAMPLES {
        assert_eq!(&words(args)[0], name, "{args}");
    }
}

#[test]
fn every_example_runs() {
    let root = env!("CARGO_MANIFEST_DIR");
    let drawings =
        std::env::temp_dir().join(format!("strandwright-examples-{}", std::process::id()));
    std::fs::create_dir_all(&drawings).unwrap();
    for (name, args) in EXAMPLES {
        let w: Vec<String> = words(args)
            .into_iter()
            .map(|w| {
                if let Some(rest) = w.strip_prefix("examples/") {
                    format!("{root}/examples/{rest}")
                } else if let Some(rest) = w.strip_prefix("drawings/") {
                    drawings.join(rest).to_string_lossy().into_owned()
                } else {
                    w
                }
            })
            .collect();
        let refs: Vec<&str> = w.iter().map(String::as_str).collect();
        let (code, out) = common::run(&refs);
        assert!(code == 0 || code == 3, "{name}: exit {code}\n{out}");
        assert!(!out.trim().is_empty(), "{name} printed nothing");
    }
}

#[test]
fn words_honour_quotes() {
    assert_eq!(words("a \"b c\" d"), vec!["a", "b c", "d"]);
    assert_eq!(words("  a  "), vec!["a"]);
    assert_eq!(words("x \"\""), vec!["x", ""]);
    assert!(words("").is_empty());
}

#[test]
fn the_examples_command_lists_them_all() {
    let out = common::ok(&["examples"]);
    assert_eq!(out.lines().count(), EXAMPLES.len() + 1);
    assert!(out.contains("strandwright design --fibre manila"), "{out}");
}

#[test]
fn every_command_answers_help() {
    for name in command_names() {
        let (code, out) = common::run(&[&name, "--help"]);
        assert_eq!(code, 0, "{name} --help gave {code}");
        assert!(out.contains("Usage: strandwright"), "{name}: {out}");
        assert!(
            out.lines().next().is_some_and(|l| !l.trim().is_empty()),
            "{name} says nothing first"
        );
    }
}

#[test]
fn every_command_refuses_an_unknown_flag() {
    for name in command_names() {
        let (code, out) = common::run(&[&name, "--no-such-flag"]);
        assert_eq!(code, 2, "{name}: {out}");
    }
}
