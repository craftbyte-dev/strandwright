use strandwright::book;
use strandwright::check::{self, Severity};

const HEAD: &str = "[ropery]\nname = \"R\"\nwalk = \"200 m\"\n";

fn order(id: &str, extra: &str) -> String {
    format!("[[order]]\nid = \"{id}\"\ncustomer = \"c\"\nfibre = \"manila\"\nsize = \"24 mm\"\nlength = \"50 m\"\n{extra}")
}

fn findings(text: &str) -> Vec<check::Finding> {
    check::check(&book::parse(text).unwrap()).unwrap()
}

#[test]
fn a_plain_order_is_clean() {
    let f = findings(&format!("{HEAD}{}", order("A", "")));
    assert!(f.is_empty(), "{f:?}");
}

#[test]
fn a_rope_too_long_for_the_walk_is_a_fault() {
    let f = findings(&format!(
        "{HEAD}{}",
        order("A", "").replace("50 m", "400 m")
    ));
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].severity, Severity::Fault);
    assert_eq!(f[0].rule, "walk");
    assert_eq!(f[0].order.as_deref(), Some("A"));
    assert!(f[0].message.contains("long splice"));
}

#[test]
fn too_few_yarns_is_a_fault_and_too_many_a_warning() {
    let few = findings(&format!(
        "{HEAD}{}",
        order("A", "yarn = \"20 ktex\"\n").replace("24 mm", "8 mm")
    ));
    assert!(
        few.iter()
            .any(|f| f.rule == "yarns" && f.severity == Severity::Fault),
        "{few:?}"
    );
    let many = findings(&format!(
        "{HEAD}{}",
        order("A", "yarn = \"600 tex\"\n").replace("24 mm", "60 mm")
    ));
    assert!(
        many.iter()
            .any(|f| f.rule == "yarns" && f.severity == Severity::Warning),
        "{many:?}"
    );
}

#[test]
fn a_rope_far_off_its_size_is_a_warning() {
    let f = findings(&format!(
        "{HEAD}{}",
        order("A", "yarn = \"9 ktex\"\n").replace("24 mm", "12 mm")
    ));
    assert!(f.iter().any(|x| x.rule == "size"), "{f:?}");
}

#[test]
fn faults_come_first() {
    let text = format!(
        "{HEAD}{}{}",
        order("W", "yarn = \"9 ktex\"\n").replace("24 mm", "12 mm"),
        order("F", "").replace("50 m", "400 m")
    );
    let f = findings(&text);
    assert!(f.len() >= 2);
    assert_eq!(f[0].severity, Severity::Fault);
    assert_eq!(Severity::Fault.word(), "fault");
    assert!(Severity::Fault > Severity::Warning);
}

#[test]
fn many_ropes_too_long_make_one_finding() {
    let f = findings(&format!(
        "{HEAD}{}",
        order("A", "count = 4\n").replace("50 m", "400 m")
    ));
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.starts_with("4 ropes need"), "{}", f[0].message);
}

#[test]
fn a_rope_too_weak_for_its_load_is_a_fault() {
    let f = findings(&format!(
        "{HEAD}{}",
        order("A", "load = \"20 kN\"\nuse = \"lifting\"\n")
    ));
    assert!(
        f.iter()
            .any(|x| x.rule == "strength" && x.severity == Severity::Fault),
        "{f:?}"
    );
    let f = findings(&format!(
        "{HEAD}{}",
        order("A", "load = \"1 kN\"\nuse = \"mooring\"\n")
    ));
    assert!(!f.iter().any(|x| x.rule == "strength"), "{f:?}");
}

#[test]
fn tar_and_splices_cut_the_working_load() {
    let b = book::parse(&format!(
        "{HEAD}{}{}",
        order("P", "").replace("manila", "hemp"),
        order("T", "tarred = \"full\"\nends = [\"short\"]\n").replace("manila", "hemp")
    ))
    .unwrap();
    let plain = check::working_load(b.order("P").unwrap()).unwrap();
    let tarred = check::working_load(b.order("T").unwrap()).unwrap();
    assert!((tarred / plain - 0.8 * 0.85).abs() < 1e-9);
}

#[test]
fn a_laid_rope_for_lifting_warns_of_torque() {
    let f = findings(&format!(
        "{HEAD}{}",
        order("A", "load = \"1 kN\"\nuse = \"lifting\"\n")
    ));
    assert!(
        f.iter()
            .any(|x| x.rule == "torque" && x.severity == Severity::Warning),
        "{f:?}"
    );
}

#[test]
fn stock_missing_or_short() {
    let none = findings(&format!("{HEAD}{}", order("A", "")));
    assert!(
        none.is_empty(),
        "a book with no stock list does not track stock: {none:?}"
    );
    let stock = "[[stock]]\nfibre = \"hemp\"\nheld = \"1 kg\"\nprice = 1.0\n";
    let f = findings(&format!("{HEAD}{stock}{}", order("A", "")));
    assert!(
        f.iter()
            .any(|x| x.rule == "stock" && x.severity == Severity::Fault),
        "{f:?}"
    );
    let f = findings(&format!(
        "{HEAD}{stock}{}",
        order("A", "").replace("manila", "hemp")
    ));
    let short = f.iter().find(|x| x.rule == "stock").unwrap();
    assert_eq!(short.severity, Severity::Warning);
    assert!(short.message.contains("buy"), "{}", short.message);
}

#[test]
fn a_late_order_is_a_warning_when_the_book_has_a_start() {
    let head = format!("{HEAD}start = \"2025-06-02\"\n");
    let f = findings(&format!("{head}{}", order("A", "due = \"2025-05-01\"\n")));
    assert!(
        f.iter()
            .any(|x| x.rule == "due" && x.message.contains("days after")),
        "{f:?}"
    );
    let f = findings(&format!("{HEAD}{}", order("A", "due = \"2025-05-01\"\n")));
    assert!(!f.iter().any(|x| x.rule == "due"), "{f:?}");
}

#[test]
fn a_rope_that_must_float_and_one_out_in_the_weather() {
    let f = findings(&format!("{HEAD}{}", order("A", "floats = true\n")));
    assert!(
        f.iter()
            .any(|x| x.rule == "floats" && x.severity == Severity::Fault),
        "{f:?}"
    );
    let f = findings(&format!(
        "{HEAD}{}",
        order("A", "floats = true\n").replace("manila", "polypropylene")
    ));
    assert!(!f.iter().any(|x| x.rule == "floats"), "{f:?}");
    let f = findings(&format!(
        "{HEAD}{}",
        order("A", "exposure = \"outdoors\"\n").replace("manila", "polypropylene")
    ));
    assert!(f.iter().any(|x| x.rule == "sunlight"), "{f:?}");
    let f = findings(&format!(
        "{HEAD}{}",
        order("A", "exposure = \"outdoors\"\n").replace("manila", "hemp")
    ));
    assert!(f.iter().any(|x| x.rule == "rot"), "{f:?}");
    let f = findings(&format!(
        "{HEAD}{}",
        order("A", "exposure = \"outdoors\"\ntarred = \"full\"\n").replace("manila", "hemp")
    ));
    assert!(!f.iter().any(|x| x.rule == "rot"), "{f:?}");
    let f = findings(&format!(
        "{HEAD}{}",
        order("A", "exposure = \"stored\"\n").replace("manila", "polypropylene")
    ));
    assert!(!f.iter().any(|x| x.rule == "sunlight"), "{f:?}");
}

#[test]
fn dates_the_ropery_cannot_keep() {
    let head = format!("{HEAD}start = \"2025-06-02\"\nclosed = [\"2025-06-20\"]\n");
    let f = findings(&format!("{head}{}", order("A", "due = \"2025-05-01\"\n")));
    assert!(
        f.iter().any(|x| x.rule == "due"
            && x.severity == Severity::Fault
            && x.message.contains("before the walk starts")),
        "{f:?}"
    );
    let f = findings(&format!("{head}{}", order("A", "due = \"2025-06-20\"\n")));
    assert!(
        f.iter()
            .any(|x| x.rule == "due" && x.message.contains("shut")),
        "{f:?}"
    );
    let f = findings(&format!("{head}{}", order("A", "due = \"2025-06-21\"\n")));
    assert!(
        f.iter()
            .any(|x| x.rule == "due" && x.message.contains("shut")),
        "a Saturday: {f:?}"
    );
    let f = findings(&format!("{head}{}", order("A", "due = \"2025-06-19\"\n")));
    assert!(!f.iter().any(|x| x.rule == "due"), "{f:?}");
}

#[test]
fn a_load_with_no_use_is_taken_as_static() {
    let f = findings(&format!("{HEAD}{}", order("A", "load = \"1 kN\"\n")));
    assert!(
        f.iter()
            .any(|x| x.rule == "use" && x.severity == Severity::Warning),
        "{f:?}"
    );
    let f = findings(&format!(
        "{HEAD}{}",
        order("A", "load = \"1 kN\"\nuse = \"static\"\n")
    ));
    assert!(!f.iter().any(|x| x.rule == "use"), "{f:?}");
}

#[test]
fn the_check_shows_one_rule_when_asked() {
    let path = format!("{}/examples/thornbury.toml", env!("CARGO_MANIFEST_DIR"));
    let (code, out) = common_run(&["check", &path, "--rule", "stock"]);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("nylon") && !out.contains("strength"), "{out}");
    let (code, out) = common_run(&["check", &path, "--rule", "torque"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("nothing to look at"), "{out}");
    assert_eq!(common_run(&["check", &path, "--rule", "colour"]).0, 2);
}

fn common_run(words: &[&str]) -> (u8, String) {
    let mut args = vec!["strandwright".to_string()];
    args.extend(words.iter().map(|w| w.to_string()));
    let mut out = Vec::new();
    match strandwright::cli::run(&args, &mut out) {
        Ok(code) => (code, String::from_utf8(out).unwrap()),
        Err(e) => (2, e.to_string()),
    }
}

#[test]
fn every_finding_carries_a_listed_rule() {
    let listed: Vec<&str> = check::RULES.iter().map(|(n, _)| *n).collect();
    let root = env!("CARGO_MANIFEST_DIR");
    let mut seen = std::collections::HashSet::new();
    for name in [
        "brackenholme.toml",
        "saltcote.toml",
        "wrenhaven.toml",
        "thornbury.toml",
    ] {
        let b = book::read(std::path::Path::new(&format!("{root}/examples/{name}"))).unwrap();
        for f in check::check(&b).unwrap() {
            assert!(listed.contains(&f.rule), "{} is not listed", f.rule);
            seen.insert(f.rule);
        }
    }
    let extra = [
        order("A", "").replace("50 m", "400 m"),
        order("B", "floats = true\nexposure = \"outdoors\"\n").replace("manila", "hemp"),
        order("C", "load = \"1 kN\"\n"),
        order("D", "yarn = \"9 ktex\"\n").replace("24 mm", "12 mm"),
        order("E", "exposure = \"outdoors\"\n").replace("manila", "polypropylene"),
        order("F", "due = \"2025-05-01\"\n"),
    ];
    let text = format!("{HEAD}start = \"2025-06-02\"\n{}", extra.join(""));
    for f in findings(&text) {
        assert!(listed.contains(&f.rule), "{} is not listed", f.rule);
        seen.insert(f.rule);
    }
    for (name, _) in check::RULES {
        assert!(
            seen.contains(name),
            "the rule {name} never fired in the tests"
        );
    }
}
