use strandwright::book;
use strandwright::plan;

fn example(name: &str) -> book::Book {
    let p = format!("{}/examples/{name}", env!("CARGO_MANIFEST_DIR"));
    book::read(std::path::Path::new(&p)).unwrap()
}

const BOOK: &str = r#"
[ropery]
name = "R"
walk = "300 m"
end_waste = "2 m"

[[stock]]
fibre = "manila"
held = "100 kg"
price = 4.0

[[order]]
id = "A"
customer = "c"
fibre = "manila"
size = "24 mm"
length = "100 m"
count = 3

[[order]]
id = "B"
customer = "c"
fibre = "manila"
size = "24 mm"
length = "40 m"

[[order]]
id = "C"
customer = "c"
fibre = "hemp"
size = "16 mm"
length = "400 m"
"#;

#[test]
fn ropes_of_one_make_share_runs() {
    let b = book::parse(BOOK).unwrap();
    let runs = plan::runs(&b).unwrap();
    let manila: Vec<_> = runs
        .iter()
        .filter(|r| r.design.rope.fibre.name == "manila")
        .collect();
    // 300 m of walk makes about 230 m of rope: two of the hundreds in one run, the third
    // and the forty in another
    assert_eq!(manila.len(), 2);
    let pieces: usize = manila.iter().map(|r| r.pieces.len()).sum();
    assert_eq!(pieces, 4);
    for r in &manila {
        assert!(!r.too_long(&b.ropery.walk), "{r:?}");
        let cuts: f64 = r.pieces.iter().map(|p| p.cut).sum();
        let gaps = (r.pieces.len() - 1) as f64 * plan::CUT_ALLOWANCE;
        assert!((r.rope - cuts - gaps).abs() < 1e-9);
    }
}

#[test]
fn a_rope_longer_than_the_walk_gets_a_run_of_its_own() {
    let b = book::parse(BOOK).unwrap();
    let runs = plan::runs(&b).unwrap();
    let hemp: Vec<_> = runs
        .iter()
        .filter(|r| r.design.rope.fibre.name == "hemp")
        .collect();
    assert_eq!(hemp.len(), 1);
    assert!(hemp[0].too_long(&b.ropery.walk));
    assert_eq!(hemp[0].orders(), vec!["C"]);
}

#[test]
fn splices_lengthen_the_cut() {
    let b = example("brackenholme.toml");
    let o = b.order("BH-101").unwrap();
    let d = o.design().unwrap();
    let cut = plan::cut_length(o, &d).unwrap();
    assert!(cut > o.length);
    let plain = b.order("BH-104").unwrap();
    let dp = plain.design().unwrap();
    assert_eq!(plan::cut_length(plain, &dp).unwrap(), plain.length);
}

#[test]
fn needs_add_up_by_fibre() {
    let b = book::parse(BOOK).unwrap();
    let runs = plan::runs(&b).unwrap();
    let needs = plan::needs(&b, &runs);
    assert_eq!(needs.len(), 2);
    let manila = needs.iter().find(|n| n.fibre.name == "manila").unwrap();
    assert_eq!(manila.held, 100.0);
    assert!((manila.fibre_mass - manila.yarn / 0.9).abs() < 1e-9);
    assert!((manila.short() - (manila.fibre_mass - 100.0).max(0.0)).abs() < 1e-9);
    let hemp = needs.iter().find(|n| n.fibre.name == "hemp").unwrap();
    assert_eq!(hemp.held, 0.0);
    assert_eq!(hemp.short(), hemp.fibre_mass);
}

#[test]
fn every_example_rope_is_planned_once() {
    for name in ["brackenholme.toml", "saltcote.toml"] {
        let b = example(name);
        let runs = plan::runs(&b).unwrap();
        let planned: usize = runs.iter().map(|r| r.pieces.len()).sum();
        let ordered: usize = b.orders.iter().map(|o| o.count).sum();
        assert_eq!(planned, ordered, "{name}");
    }
}
