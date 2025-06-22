mod common;

/// Values that have broken sums before: none of them may make a command panic, and none may
/// leave a NaN or an infinity in what it prints.
const SPOILED: [&str; 10] = [
    "nan mm",
    "inf mm",
    "-inf mm",
    "1e300 mm",
    "1e-300 mm",
    "0 mm",
    "-24 mm",
    "24",
    "mm",
    "1e11 m",
];

fn clean(words: &[&str]) {
    let result = std::panic::catch_unwind(|| common::run(words));
    let (code, out) = result.unwrap_or_else(|_| panic!("{words:?} panicked"));
    assert!(matches!(code, 0 | 2 | 3), "{words:?}: exit {code}");
    let lower = out.to_ascii_lowercase();
    if code != 2 {
        assert!(
            !lower.contains("nan") && !lower.contains(" inf"),
            "{words:?} printed:\n{out}"
        );
    }
}

#[test]
fn spoiled_sizes_never_panic() {
    for bad in SPOILED {
        for cmd in ["design", "strength", "stretch", "coil", "braid", "compare"] {
            let mut words = vec![cmd, "--size", bad];
            if cmd != "compare" {
                words.extend(["--fibre", "manila"]);
            }
            clean(&words);
        }
        clean(&["show", bad]);
        clean(&["convert", bad, "m"]);
        clean(&["measure", "--size", bad, "--lay", "70 mm"]);
        clean(&["measure", "--size", "24 mm", "--lay", bad]);
        clean(&["walk", "--fibre", "hemp", "--size", "20 mm", "--walk", bad]);
        clean(&[
            "hooks", "--fibre", "hemp", "--size", "20 mm", "--length", bad,
        ]);
        clean(&["splice", "--fibre", "hemp", "--size", "20 mm", "--eye", bad]);
        clean(&[
            "reel", "--fibre", "hemp", "--size", "20 mm", "--flange", bad, "--barrel", "0.4 m",
            "--width", "0.5 m",
        ]);
        clean(&["tar", "--fibre", "hemp", "--size", "20 mm", "--length", bad]);
    }
}

#[test]
fn spoiled_forces_counts_and_angles_never_panic() {
    for bad in ["nan kN", "inf kN", "1e300 kN", "0 kN", "-5 kN", "1e-300 kN"] {
        clean(&["size", "--fibre", "manila", "--load", bad]);
        clean(&["compare", "--load", bad]);
        clean(&[
            "stretch", "--fibre", "manila", "--size", "24 mm", "--load", bad,
        ]);
    }
    for bad in [
        "nan tex",
        "inf tex",
        "1e-300 tex",
        "0 Nm",
        "1e300 Nm",
        "-3 tex",
    ] {
        clean(&["yarn", "--fibre", "hemp", "--count", bad]);
        clean(&[
            "design", "--fibre", "hemp", "--size", "20 mm", "--yarn", bad,
        ]);
    }
    for bad in ["nan", "inf", "-30", "89.9", "1e9", "0"] {
        clean(&[
            "yarn", "--fibre", "hemp", "--count", "3 ktex", "--angle", bad,
        ]);
        clean(&[
            "braid", "--fibre", "nylon", "--size", "20 mm", "--angle", bad,
        ]);
    }
}

#[test]
fn spoiled_falls_and_masses_never_panic() {
    for (mass, fall) in [
        ("nan kg", "1 m"),
        ("80 kg", "nan m"),
        ("1e300 kg", "1 m"),
        ("80 kg", "1e300 m"),
        ("1e-300 kg", "0 m"),
    ] {
        clean(&[
            "stretch", "--fibre", "nylon", "--size", "12 mm", "--drop", mass, "--fall", fall,
        ]);
    }
}

#[test]
fn spoiled_order_books_are_refused_cleanly() {
    let dir = std::env::temp_dir().join(format!("strandwright-robust-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let cases = [
        "[ropery]\nname = \"R\"\nwalk = \"nan m\"\n",
        "[ropery]\nname = \"R\"\nwalk = \"300 m\"\nwage = nan\n",
        "[ropery]\nname = \"R\"\nwalk = \"300 m\"\n[[stock]]\nfibre = \"hemp\"\nheld = \"1 kg\"\nprice = inf\n",
        "[ropery]\nname = \"R\"\nwalk = \"300 m\"\n[[order]]\nid = \"A\"\ncustomer = \"c\"\nfibre = \"hemp\"\nsize = \"1e300 mm\"\nlength = \"10 m\"\n",
        "[ropery]\nname = \"R\"\nwalk = \"300 m\"\n[[order]]\nid = \"A\"\ncustomer = \"c\"\nfibre = \"hemp\"\nsize = \"10 mm\"\nlength = \"1e11 m\"\n",
        "[ropery]\nname = \"R\"\nwalk = \"1e11 m\"\n[[order]]\nid = \"A\"\ncustomer = \"c\"\nfibre = \"hemp\"\nsize = \"10 mm\"\nlength = \"1e10 m\"\nstart = \"2025-01-06\"\n",
    ];
    for (i, text) in cases.iter().enumerate() {
        let path = dir.join(format!("book{i}.toml"));
        std::fs::write(&path, text).unwrap();
        let p = path.to_str().unwrap();
        for cmd in ["info", "plan", "schedule", "cost", "check", "report"] {
            clean(&[cmd, p]);
        }
    }
}

#[test]
fn spoiled_values_in_the_later_commands_never_panic() {
    let book = format!("{}/examples/brackenholme.toml", env!("CARGO_MANIFEST_DIR"));
    for bad in SPOILED {
        clean(&[
            "grommet", "--fibre", "manila", "--size", "16 mm", "--inside", bad,
        ]);
        clean(&[
            "grommet", "--fibre", "manila", "--size", bad, "--inside", "200 mm",
        ]);
        clean(&[
            "serve", "--fibre", "hemp", "--size", "20 mm", "--length", bad,
        ]);
        clean(&[
            "serve",
            "--fibre",
            "hemp",
            "--size",
            "20 mm",
            "--length",
            "1 m",
            "--marline",
            bad,
        ]);
        clean(&["top", "--fibre", "manila", "--size", bad]);
        clean(&["top", "--fibre", "manila", "--size", "24 mm", "--walk", bad]);
        clean(&["wet", "--fibre", "hemp", "--size", "20 mm", "--length", bad]);
        clean(&[
            "match",
            "--fibre",
            "hemp",
            "--size",
            "24 mm",
            "--old-lay",
            bad,
        ]);
        clean(&[
            "match",
            "--fibre",
            "hemp",
            "--size",
            bad,
            "--old-lay",
            "60 mm",
        ]);
        clean(&[
            "quote", &book, "--fibre", "hemp", "--size", "20 mm", "--length", bad,
        ]);
        clean(&[
            "quote", &book, "--fibre", "hemp", "--size", bad, "--length", "20 m",
        ]);
        clean(&[
            "weigh", "--fibre", "manila", "--mass", "80 kg", "--length", bad,
        ]);
        clean(&[
            "weigh", "--fibre", "manila", "--mass", "80 kg", "--size", bad,
        ]);
        clean(&[
            "strength", "--fibre", "manila", "--size", "24 mm", "--pin", bad,
        ]);
        clean(&[
            "design",
            "--fibre",
            "manila",
            "--size",
            bad,
            "--compare",
            "hardness",
        ]);
        clean(&[
            "spin", "--fibre", "hemp", "--count", "3 ktex", "--yarns", "80", "--walk", bad,
        ]);
    }
    for bad in ["nan kg", "inf kg", "1e300 kg", "0 kg", "-3 kg", "1e-300 kg"] {
        clean(&[
            "weigh", "--fibre", "manila", "--mass", bad, "--length", "100 m",
        ]);
        clean(&[
            "weigh", "--fibre", "manila", "--mass", bad, "--size", "24 mm",
        ]);
    }
    for bad in ["nan m/s", "inf m/s", "0 m/s", "1e300 m/s", "-1 m/s"] {
        clean(&[
            "spin", "--fibre", "hemp", "--count", "3 ktex", "--pace", bad,
        ]);
        clean(&[
            "spin",
            "--fibre",
            "hemp",
            "--count",
            "3 ktex",
            "--delivery",
            bad,
        ]);
    }
    for bad in ["nan", "inf", "-5", "0", "1e300"] {
        clean(&[
            "design",
            "--fibre",
            "manila",
            "--size",
            "24 mm",
            "--lay-angle",
            bad,
        ]);
        clean(&[
            "design",
            "--fibre",
            "manila",
            "--size",
            "24 mm",
            "--strand-angle",
            bad,
        ]);
        clean(&[
            "spin", "--fibre", "hemp", "--count", "3 ktex", "--ratio", bad,
        ]);
    }
}
