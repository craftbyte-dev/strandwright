mod common;

fn example(name: &str) -> String {
    format!("{}/examples/{name}", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn a_design_as_json_matches_the_table() {
    let out = common::ok(&["design", "--fibre", "manila", "--size", "24 mm", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["fibre"], "manila");
    assert_eq!(v["construction"], "hawser");
    assert_eq!(v["hands"], serde_json::json!(["Z", "S", "Z"]));
    let d = v["diameter_m"].as_f64().unwrap();
    assert!((d - 0.024).abs() < 0.0005, "{d}");
    let table = common::ok(&["design", "--fibre", "manila", "--size", "24 mm"]);
    let yarns = common::number_after(&table, "yarns a strand");
    assert_eq!(v["strand"]["yarns"].as_f64().unwrap(), yarns);
    assert!(v["heart_m"].is_null() && v["cable"].is_null());
    assert!(v["breaking_n"].as_f64().unwrap() <= v["built_up_n"].as_f64().unwrap() + 1.0);
}

#[test]
fn a_cable_and_a_shroud_carry_their_extras() {
    let v: serde_json::Value = serde_json::from_str(&common::ok(&[
        "design", "--fibre", "manila", "--size", "60 mm", "--kind", "cable", "--json",
    ]))
    .unwrap();
    assert!(v["cable"]["lay_m"].as_f64().unwrap() > 0.0);
    let v: serde_json::Value = serde_json::from_str(&common::ok(&[
        "design", "--fibre", "hemp", "--size", "30 mm", "--kind", "shroud", "--json",
    ]))
    .unwrap();
    assert!(v["heart_m"].as_f64().unwrap() > 0.0);
}

#[test]
fn a_book_as_json_carries_every_order() {
    let out = common::ok(&["info", &example("brackenholme.toml"), "--json"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["ropery"]["name"], "Brackenholme Ropery");
    assert_eq!(v["orders"].as_array().unwrap().len(), 5);
    assert_eq!(v["stock"].as_array().unwrap().len(), 3);
    let o = &v["orders"][1];
    assert_eq!(o["id"], "BH-102");
    assert_eq!(o["tarred"], "half");
    assert_eq!(o["design"]["construction"], "shroud");
    assert_eq!(
        v["orders"][0]["ends"],
        serde_json::json!(["eye splice", "back splice"])
    );
}
