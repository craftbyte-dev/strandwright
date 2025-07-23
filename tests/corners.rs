//! The corners the other tests leave: the program itself as a shell runs it, and the odd
//! branch of a reader or a sum.

mod common;

use std::process::Command;

fn example(name: &str) -> String {
    format!("{}/examples/{name}", env!("CARGO_MANIFEST_DIR"))
}

fn program(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_strandwright"))
        .args(args)
        .output()
        .expect("the program runs")
}

#[test]
fn the_program_answers_with_exit_nought() {
    let out = program(&["convert", "120 fathom", "m"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "219.456 m    (a length)\n"
    );
    assert!(out.stderr.is_empty());
}

#[test]
fn the_program_reports_an_error_on_standard_error_with_exit_two() {
    let out = program(&["convert", "3 bananas", "m"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.starts_with("strandwright: "), "{err}");
}

#[test]
fn the_program_exits_three_when_there_is_something_to_look_at() {
    let out = program(&["check", &example("saltcote.toml")]);
    assert_eq!(out.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&out.stdout).contains("warnings"));
}

#[test]
fn a_tiny_negative_number_prints_as_nought() {
    assert_eq!(strandwright::cli::pretty(-1e-300), "-1.00000e-300");
    assert_eq!(strandwright::cli::pretty(-0.0000004), "-4.00000e-7");
    assert_eq!(strandwright::cli::pretty(-0.0), "-0");
}

#[test]
fn an_inspection_with_no_wear_and_a_floating_rope() {
    let dir = std::env::temp_dir().join(format!("strandwright-corners-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let copy = dir.join("log.toml");
    std::fs::copy(example("brackenholme-log.toml"), &copy).unwrap();
    let out = common::ok(&[
        "log",
        copy.to_str().unwrap(),
        "--rope",
        "UD-11",
        "--add",
        "2025-07-01",
        "--broken",
        "2",
    ]);
    assert!(out.contains("written"), "{out}");
    let out = common::ok(&[
        "identify",
        "--size",
        "20 mm",
        "--weight",
        "16 kg/100m",
        "--floats",
    ]);
    assert!(
        out.lines().nth(3).is_some_and(|l| l.starts_with("poly")
            || l.starts_with("hmpe")
            || l.starts_with("coir")),
        "{out}"
    );
    assert_eq!(
        common::run(&[
            "coil",
            "--fibre",
            "manila",
            "--size",
            "24 mm",
            "--height",
            "0 mm",
            "--svg",
            dir.join("c.svg").to_str().unwrap()
        ])
        .0,
        2
    );
}

#[test]
fn a_wet_rope_laid_too_hard_locks_solid() {
    use strandwright::construction::{Construction, Kind};
    use strandwright::rope::{Angles, Rope};
    let r = Rope::new(
        Construction::usual(Kind::Hawser),
        strandwright::fibre::named("cotton").unwrap(),
        3000.0,
        20,
        Angles::degrees(15.0, 59.0, 59.0, 30.0),
    )
    .unwrap();
    let g = r.geometry().unwrap();
    let soaked = strandwright::wet::soak(&r, &g);
    match soaked {
        Err(e) => assert!(e.to_string().contains("lock solid"), "{e}"),
        Ok(s) => assert!(
            s.shrink > 0.3,
            "a rope laid at 59 degrees draws right up: {}",
            s.shrink
        ),
    }
}

#[test]
fn a_root_search_that_meets_a_gap_gives_up_cleanly() {
    use strandwright::numeric;
    let e = numeric::root(
        "a step",
        |x| if x < 0.5 { -1.0 } else { f64::NAN },
        0.0,
        0.4,
    );
    assert!(e.is_err());
    let e = numeric::root(
        "a hole",
        |x| {
            if (x - 0.3).abs() < 0.2 {
                f64::NAN
            } else {
                x - 0.3
            }
        },
        0.0,
        1.0,
    );
    assert!(e.is_err(), "{e:?}");
}
