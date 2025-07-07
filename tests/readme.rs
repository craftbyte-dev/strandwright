mod common;

/// The README's samples: each fenced text block that opens with `$ strandwright` and the
/// output printed under it.
fn samples() -> Vec<(String, String)> {
    let text =
        std::fs::read_to_string(format!("{}/README.md", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let mut out = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if line != "```text" {
            continue;
        }
        let Some(first) = lines.next() else { break };
        let Some(cmd) = first.strip_prefix("$ strandwright ") else {
            continue;
        };
        let mut expect = String::new();
        for l in lines.by_ref() {
            if l == "```" {
                break;
            }
            expect.push_str(l);
            expect.push('\n');
        }
        out.push((cmd.to_string(), expect));
    }
    out
}

#[test]
fn the_readme_has_samples() {
    assert!(samples().len() >= 5, "{:?}", samples());
}

#[test]
fn every_readme_sample_prints_what_it_shows() {
    let root = env!("CARGO_MANIFEST_DIR");
    for (cmd, expect) in samples() {
        let words: Vec<String> = strandwright::cli::words(&cmd)
            .into_iter()
            .map(|w| match w.strip_prefix("examples/") {
                Some(rest) => format!("{root}/examples/{rest}"),
                None => w,
            })
            .collect();
        let refs: Vec<&str> = words.iter().map(String::as_str).collect();
        let (code, out) = common::run(&refs);
        assert!(code == 0 || code == 3, "{cmd}: exit {code}\n{out}");
        assert_eq!(out, expect, "the README's sample of `{cmd}` has drifted");
    }
}

#[test]
fn the_readme_table_names_every_command() {
    let text =
        std::fs::read_to_string(format!("{}/README.md", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let mut listed: Vec<String> = text
        .lines()
        .filter_map(|l| l.strip_prefix("| `"))
        .filter_map(|l| l.split('`').next())
        .map(str::to_string)
        .collect();
    listed.sort();
    let mut names = strandwright::cli::command_names();
    names.sort();
    assert_eq!(listed, names);
}

/// The quantities quoted in backticks in the README's Quantities section.
fn quoted_quantities() -> Vec<String> {
    let text =
        std::fs::read_to_string(format!("{}/README.md", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let section = text
        .split("## Quantities")
        .nth(1)
        .and_then(|s| s.split("\n## ").next())
        .expect("the README has a Quantities section");
    section
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|q| q.chars().next().is_some_and(|c| c.is_ascii_digit()))
        .map(str::to_string)
        .collect()
}

#[test]
fn every_quantity_the_readme_quotes_reads() {
    use strandwright::units::{self, Dimension};
    let quoted = quoted_quantities();
    assert!(quoted.len() >= 8, "{quoted:?}");
    for q in quoted {
        let read =
            units::size(&q).is_ok() || Dimension::ALL.iter().any(|&d| units::read(d, &q).is_ok());
        assert!(read, "the README quotes {q:?} and nothing reads it");
    }
}

#[test]
fn every_example_file_the_readme_names_is_there() {
    let root = env!("CARGO_MANIFEST_DIR");
    let text = std::fs::read_to_string(format!("{root}/README.md")).unwrap();
    let mut named = 0;
    for word in text.split(|c: char| c.is_whitespace() || c == '`') {
        if let Some(rest) = word.strip_prefix("examples/") {
            let file = rest.trim_end_matches(['.', ',', ';', ':']);
            assert!(
                std::path::Path::new(&format!("{root}/examples/{file}")).exists(),
                "{file}"
            );
            named += 1;
        }
    }
    assert!(named >= 2);
}

#[test]
fn the_readme_names_every_field_the_template_writes() {
    let readme =
        std::fs::read_to_string(format!("{}/README.md", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let section = readme
        .split("## The order book's fields")
        .nth(1)
        .unwrap()
        .split("\n## ")
        .next()
        .unwrap();
    let starter = strandwright::template::Starter {
        name: "R".into(),
        walk: 300.0,
        system: strandwright::units::System::Metric,
        fibre: "hemp".into(),
        currency: "GBP".into(),
    };
    let template = strandwright::template::order_book(&starter).unwrap();
    let mut fields = 0;
    for line in template.lines() {
        let Some((key, _)) = line.split_once(" = ") else {
            continue;
        };
        let key = key.trim();
        assert!(
            section.contains(&format!("`{key}`")),
            "the README does not name the field {key}"
        );
        fields += 1;
    }
    assert!(fields > 25, "{fields}");
}
