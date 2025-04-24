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
