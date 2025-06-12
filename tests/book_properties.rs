mod common;

use common::Rng;
use strandwright::{book, check, cost, plan, schedule};

const FIBRES: [&str; 7] = [
    "manila",
    "hemp",
    "sisal",
    "nylon",
    "polyester",
    "polypropylene",
    "cotton",
];
const KINDS: [&str; 3] = ["hawser", "hawser", "shroud"];
const ENDS: [&str; 4] = ["[]", "[\"eye\"]", "[\"back\", \"eye\"]", "[\"short\"]"];

/// A random but well formed order book.
fn random_book(rng: &mut Rng) -> String {
    let walk = rng.range(150.0, 400.0);
    let mut s = format!(
        "[ropery]\nname = \"R\"\nwalk = \"{walk:.0} m\"\nstart = \"2025-03-03\"\nwage = {:.2}\ncrew = {}\n",
        rng.range(10.0, 30.0),
        rng.int(2, 6)
    );
    for f in FIBRES {
        if rng.unit() < 0.7 {
            s.push_str(&format!(
                "[[stock]]\nfibre = \"{f}\"\nheld = \"{:.0} kg\"\nprice = {:.2}\n",
                rng.range(0.0, 600.0),
                rng.range(1.0, 8.0)
            ));
        }
    }
    for i in 0..rng.int(1, 9) {
        let fibre = *rng.pick(&FIBRES);
        let natural = ["manila", "hemp", "sisal", "cotton"].contains(&fibre);
        let tar = if natural && rng.unit() < 0.3 {
            "tarred = \"half\"\n"
        } else {
            ""
        };
        s.push_str(&format!(
            "[[order]]\nid = \"O{i}\"\ncustomer = \"c\"\nfibre = \"{fibre}\"\nsize = \"{:.0} mm\"\nkind = \"{}\"\nlength = \"{:.0} m\"\ncount = {}\nends = {}\neye = \"300 mm\"\ndue = \"2025-0{}-1{}\"\n{tar}",
            rng.range(8.0, 40.0),
            rng.pick(&KINDS),
            rng.range(10.0, 450.0),
            rng.int(1, 5),
            rng.pick(&ENDS),
            rng.int(3, 9),
            rng.int(0, 9),
        ));
    }
    s
}

#[test]
fn every_rope_is_planned_once_and_runs_hold_one_make() {
    let mut rng = Rng::new(48_101);
    for _ in 0..60 {
        let text = random_book(&mut rng);
        let b = book::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
        let runs = plan::runs(&b).unwrap();
        let planned: usize = runs.iter().map(|r| r.pieces.len()).sum();
        let ordered: usize = b.orders.iter().map(|o| o.count).sum();
        assert_eq!(planned, ordered, "{text}");
        for r in &runs {
            for p in &r.pieces {
                let o = b.order(&p.order).unwrap();
                assert_eq!(o.spec.fibre.name, r.design.rope.fibre.name);
            }
            if r.pieces.len() > 1 {
                assert!(
                    !r.too_long(&b.ropery.walk),
                    "a shared run over the walk: {text}"
                );
            }
        }
    }
}

#[test]
fn costs_schedules_and_checks_never_fail_on_a_good_book() {
    let mut rng = Rng::new(48_102);
    for _ in 0..40 {
        let text = random_book(&mut rng);
        let b = book::parse(&text).unwrap();
        let runs = plan::runs(&b).unwrap();
        for c in cost::costings(&b, &runs).unwrap() {
            assert!(c.cost() >= 0.0 && c.price() >= c.cost(), "{c:?}");
        }
        let slots = schedule::schedule(&b, &runs, None).unwrap();
        assert_eq!(slots.len(), runs.len());
        for w in slots.windows(2) {
            assert!(w[1].start >= w[0].end - 1e-9);
        }
        let found = check::check(&b).unwrap();
        let too_long = runs.iter().any(|r| r.too_long(&b.ropery.walk));
        assert_eq!(too_long, found.iter().any(|f| f.rule == "walk"), "{text}");
    }
}
