use strandwright::book;
use strandwright::cost;
use strandwright::plan;

fn example(name: &str) -> book::Book {
    let p = format!("{}/examples/{name}", env!("CARGO_MANIFEST_DIR"));
    book::read(std::path::Path::new(&p)).unwrap()
}

#[test]
fn every_order_is_costed_and_priced_above_cost() {
    let b = example("brackenholme.toml");
    let runs = plan::runs(&b).unwrap();
    let c = cost::costings(&b, &runs).unwrap();
    assert_eq!(c.len(), b.orders.len());
    for x in &c {
        assert!(x.fibre > 0.0 && x.labour > 0.0, "{x:?}");
        assert!((x.overhead - x.labour * 0.35).abs() < 1e-9);
        assert!((x.price() - x.cost() * 1.15).abs() < 1e-9);
        assert!(!x.unpriced);
        assert!(x.per_metre() > 0.0);
    }
}

#[test]
fn only_tarred_orders_pay_for_tar() {
    let b = example("brackenholme.toml");
    let runs = plan::runs(&b).unwrap();
    let c = cost::costings(&b, &runs).unwrap();
    let tar = |id: &str| c.iter().find(|x| x.order == id).unwrap().tar;
    assert!(tar("BH-102") > 0.0);
    assert!(tar("BH-103") > tar("BH-102"));
    assert_eq!(tar("BH-101"), 0.0);
}

#[test]
fn ropes_sharing_a_run_share_its_cost_by_length() {
    let text = r#"
[ropery]
name = "R"
walk = "300 m"
wage = 20.0
[[stock]]
fibre = "manila"
held = "500 kg"
price = 4.0
[[order]]
id = "LONG"
customer = "c"
fibre = "manila"
size = "16 mm"
length = "150 m"
[[order]]
id = "SHORT"
customer = "c"
fibre = "manila"
size = "16 mm"
length = "50 m"
"#;
    let b = book::parse(text).unwrap();
    let runs = plan::runs(&b).unwrap();
    assert_eq!(runs.len(), 1);
    let c = cost::costings(&b, &runs).unwrap();
    let (l, s) = (&c[0], &c[1]);
    assert!((l.fibre / s.fibre - 3.0).abs() < 1e-9);
    assert!((l.labour / s.labour - 3.0).abs() < 1e-9);
}

#[test]
fn an_unstocked_fibre_is_flagged() {
    let text = "[ropery]\nname = \"R\"\nwalk = \"300 m\"\n[[order]]\nid = \"X\"\ncustomer = \"c\"\nfibre = \"jute\"\nsize = \"10 mm\"\nlength = \"20 m\"\n";
    let b = book::parse(text).unwrap();
    let runs = plan::runs(&b).unwrap();
    let c = cost::costings(&b, &runs).unwrap();
    assert!(c[0].unpriced);
    assert_eq!(c[0].fibre, 0.0);
    assert!(book::parse("[ropery]\nname = \"R\"\nwalk = \"300 m\"\ntar_price = -1.0\n").is_err());
}
