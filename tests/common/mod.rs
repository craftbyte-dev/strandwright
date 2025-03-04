//! Helpers shared by the integration tests.
#![allow(dead_code)]

/// Run the command line with the given words after the program name; returns the exit code
/// (2 for an error, as `main` would) and everything written to the output, with the error
/// message appended when there was one.
pub fn run(words: &[&str]) -> (u8, String) {
    let mut args = vec!["strandwright".to_string()];
    args.extend(words.iter().map(|w| w.to_string()));
    let mut out = Vec::new();
    match strandwright::cli::run(&args, &mut out) {
        Ok(code) => (code, String::from_utf8(out).expect("output is UTF-8")),
        Err(e) => {
            let mut text = String::from_utf8(out).expect("output is UTF-8");
            text.push_str(&e.to_string());
            (2, text)
        }
    }
}

/// Run the command line and insist it answered with exit 0; returns what it printed.
#[track_caller]
pub fn ok(words: &[&str]) -> String {
    let (code, out) = run(words);
    assert_eq!(code, 0, "{words:?} gave {code}: {out}");
    out
}

/// Assert two numbers agree within a relative tolerance (or an absolute one near zero).
#[track_caller]
pub fn close(got: f64, want: f64, rel: f64) {
    let scale = want.abs().max(1e-12);
    assert!(
        (got - want).abs() <= rel * scale,
        "got {got}, wanted {want} within {rel}"
    );
}

/// The number that follows a label on a line of output, as in "diameter: 24.1 mm".
#[track_caller]
pub fn number_after(out: &str, label: &str) -> f64 {
    let line = out
        .lines()
        .find(|l| l.trim_start().starts_with(label))
        .unwrap_or_else(|| panic!("no line starting {label:?} in:\n{out}"));
    let rest = line.trim_start()[label.len()..].trim_start_matches([':', ' ']);
    let num: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | ','))
        .filter(|&c| c != ',')
        .collect();
    num.parse()
        .unwrap_or_else(|_| panic!("no number after {label:?} in {line:?}"))
}
