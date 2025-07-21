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

#[test]
fn ci_runs_every_command() {
    let ci = std::fs::read_to_string(format!(
        "{}/.github/workflows/ci.yml",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let job = ci
        .split("  examples:")
        .nth(1)
        .expect("the CI has an examples job");
    // the command is the first word after $sw that is not a flag
    let run: Vec<&str> = job
        .lines()
        .filter_map(|l| {
            let mut words = l.split_whitespace().skip_while(|w| *w != "$sw").skip(1);
            words.find(|w| !w.starts_with("--"))
        })
        .collect();
    for name in command_names() {
        assert!(
            run.contains(&name.as_str()),
            "the CI examples never run {name}"
        );
    }
}

#[test]
fn the_changelog_leads_with_this_version() {
    let root = env!("CARGO_MANIFEST_DIR");
    let log = std::fs::read_to_string(format!("{root}/CHANGELOG.md")).unwrap();
    let first = log.lines().find(|l| l.starts_with("## ")).unwrap();
    let version = env!("CARGO_PKG_VERSION");
    assert!(
        first.starts_with(&format!("## {version},")),
        "{first} is not {version}"
    );
    let (code, out) = common::run(&["--version"]);
    assert_eq!(code, 0);
    assert_eq!(out.trim(), format!("strandwright {version}"));
}

#[test]
fn every_file_the_ci_reads_is_there() {
    let root = env!("CARGO_MANIFEST_DIR");
    let ci = std::fs::read_to_string(format!("{root}/.github/workflows/ci.yml")).unwrap();
    let mut named = 0;
    for word in ci.split(|c: char| c.is_whitespace() || c == '"') {
        let Some(rest) = word.strip_prefix("examples/") else {
            continue;
        };
        let rest = rest.trim_end_matches([';', ',', ')']);
        if rest.contains('$') || rest.starts_with("no-such") {
            continue;
        }
        assert!(
            std::path::Path::new(&format!("{root}/examples/{rest}")).exists(),
            "the CI reads examples/{rest}"
        );
        named += 1;
    }
    assert!(named > 20, "{named}");
}
