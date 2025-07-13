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

#[test]
fn a_plan_as_json() {
    let out = common::ok(&["plan", &example("brackenholme.toml"), "--json"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    let runs = v["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 7);
    let pieces: usize = runs
        .iter()
        .map(|r| r["pieces"].as_array().unwrap().len())
        .sum();
    assert_eq!(pieces, 11);
    assert!(runs.iter().all(|r| r["too_long"] == false));
    assert_eq!(v["fibre"].as_array().unwrap().len(), 3);
    assert_eq!(v["walk_m"].as_f64().unwrap(), 300.0);
}

#[test]
fn a_schedule_as_json() {
    let out = common::ok(&["schedule", &example("brackenholme.toml"), "--json"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    let slots = v["slots"].as_array().unwrap();
    assert_eq!(slots.len(), 7);
    assert_eq!(slots[0]["starts"], "2025-05-05");
    assert!(slots.iter().all(|s| s["days_late"].is_null()));
    let out = common::ok(&[
        "schedule",
        &example("brackenholme.toml"),
        "--json",
        "--from",
        "2025-09-01",
    ]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert!(v["slots"][0]["days_late"].as_i64().unwrap() > 0);
}

#[test]
fn the_catalogues_as_json() {
    let v: serde_json::Value = serde_json::from_str(&common::ok(&["fibres", "--json"])).unwrap();
    let fibres = v["fibres"].as_array().unwrap();
    assert_eq!(fibres.len(), strandwright::fibre::all().count());
    let manila = fibres.iter().find(|f| f["name"] == "manila").unwrap();
    assert_eq!(manila["aliases"][0], "abaca");
    assert_eq!(manila["natural"], true);
    assert!(fibres.iter().find(|f| f["name"] == "nylon").unwrap()["staple_m"].is_null());
    let v: serde_json::Value = serde_json::from_str(&common::ok(&["knots", "--json"])).unwrap();
    assert!(v["ends"]
        .as_array()
        .unwrap()
        .iter()
        .any(|e| e["name"] == "bowline" && e["keeps"] == 0.6));
    assert!(v["uses"]
        .as_array()
        .unwrap()
        .iter()
        .any(|u| u["name"] == "people" && u["factor"] == 12.0));
    assert_eq!(common::run(&["fibres", "--json", "--sort", "name"]).0, 2);
}

#[test]
fn the_fibres_json_matches_the_catalogue_entry_for_entry() {
    let v: serde_json::Value = serde_json::from_str(&common::ok(&["fibres", "--json"])).unwrap();
    for (j, f) in v["fibres"]
        .as_array()
        .unwrap()
        .iter()
        .zip(strandwright::fibre::all())
    {
        assert_eq!(j["name"], f.name);
        assert_eq!(j["tenacity_n_per_tex"].as_f64().unwrap(), f.tenacity);
        assert_eq!(j["guide_n_per_mm2"].as_f64().unwrap(), f.guide);
        assert_eq!(j["floats"].as_bool().unwrap(), f.floats);
    }
}

#[test]
fn the_check_as_json_keeps_its_exit_code() {
    let (code, out) = common::run(&["check", &example("thornbury.toml"), "--json"]);
    assert_eq!(code, 3);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["faults"], 3);
    assert_eq!(v["warnings"], 1);
    let first = &v["findings"][0];
    assert_eq!(first["severity"], "fault");
    assert_eq!(first["rule"], "strength");
    let stock = v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["rule"] == "stock")
        .unwrap();
    assert!(stock["order"].is_null());
}
