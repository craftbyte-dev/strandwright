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

/// A small seeded generator for property tests: the same seed gives the same cases on every
/// machine, so a failure can be run again.
pub struct Rng(u64);

impl Rng {
    /// A generator from a seed.
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    /// The next value, uniform in 0 to 1.
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A value uniform between `lo` and `hi`.
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }

    /// A whole number from `lo` to `hi` inclusive.
    pub fn int(&mut self, lo: usize, hi: usize) -> usize {
        lo + (self.unit() * (hi - lo + 1) as f64) as usize % (hi - lo + 1)
    }

    /// One of a slice's items.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.int(0, items.len() - 1)]
    }
}
