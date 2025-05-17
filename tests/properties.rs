mod common;

use common::Rng;
use strandwright::construction::Kind;
use strandwright::design::{self, Hardness, Spec};
use strandwright::{fibre, measure, strength, walk};

const CASES: usize = 150;

fn random_spec(rng: &mut Rng) -> Spec {
    let fibres: Vec<&'static fibre::Fibre> = fibre::all().collect();
    let kind = *rng.pick(&Kind::ALL);
    let lo = if kind == Kind::Cable { 0.03 } else { 0.006 };
    let f = fibres[rng.int(0, fibres.len() - 1)];
    let mut s = Spec::new(kind, f, rng.range(lo, 0.08)).unwrap();
    s.hardness = *rng.pick(&Hardness::ALL);
    s
}

#[test]
fn designs_come_within_a_yarn_of_their_size() {
    let mut rng = Rng::new(48_001);
    for _ in 0..CASES {
        let s = random_spec(&mut rng);
        let d = design::design(&s).unwrap();
        let allowed = 0.6 / d.rope.yarns as f64 + 1e-9;
        assert!(d.error().abs() <= allowed.max(0.5), "{s:?}: {}", d.error());
        if d.rope.yarns >= 10 {
            assert!(
                d.error().abs() <= allowed,
                "{s:?}: {} with {} yarns",
                d.error(),
                d.rope.yarns
            );
        }
    }
}

#[test]
fn a_ropes_weight_is_the_yarn_in_it() {
    let mut rng = Rng::new(48_002);
    for _ in 0..CASES {
        let d = design::design(&random_spec(&mut rng)).unwrap();
        let g = &d.geometry;
        let strands = d.rope.construction.kind.strands();
        let yarn = g.yarn_per_metre(strands, d.rope.yarns) * d.rope.yarn_tex * 1e-6;
        // a shroud's heart is the one weight that is not strand yarn
        let heart = g.heart.map_or(0.0, |h| {
            std::f64::consts::PI / 4.0 * h * h * d.rope.fibre.density * d.rope.packing * 0.5
        });
        assert!(
            (yarn + heart - g.mass).abs() < 1e-9 * g.mass.max(1.0),
            "{d:?}"
        );
    }
}

#[test]
fn measuring_a_rope_gives_back_its_lay() {
    let mut rng = Rng::new(48_003);
    for _ in 0..CASES {
        let s = random_spec(&mut rng);
        if s.construction.kind == Kind::Cable {
            continue;
        }
        let d = design::design(&s).unwrap();
        let g = &d.geometry;
        let m =
            measure::measure(d.rope.construction.kind.strands(), g.diameter, g.lay_length).unwrap();
        assert!((m.angle - d.rope.angles.lay).abs() < 1e-6, "{s:?}");
    }
}

#[test]
fn walk_and_rope_lengths_invert() {
    let mut rng = Rng::new(48_004);
    for _ in 0..CASES {
        let d = design::design(&random_spec(&mut rng)).unwrap();
        let length = rng.range(5.0, 400.0);
        let waste = rng.range(0.0, 3.0);
        let need = walk::walk_for_rope(length, waste, &d.geometry).unwrap();
        let w = walk::Walk::with_waste(need, waste).unwrap();
        assert!((walk::rope_from_walk(&w, &d.geometry) - length).abs() < 1e-9 * length);
    }
}

#[test]
fn strength_rises_with_size_and_never_beats_the_yarns() {
    let mut rng = Rng::new(48_005);
    for _ in 0..CASES {
        let s = random_spec(&mut rng);
        let small = design::design(&s).unwrap();
        let mut big = s.clone();
        big.diameter *= 1.5;
        let large = design::design(&big).unwrap();
        let a = strength::breaking_force(&small.rope).unwrap();
        let b = strength::breaking_force(&large.rope).unwrap();
        assert!(b.force > a.force, "{s:?}");
        assert!(
            a.efficiency() < 1.0 && a.efficiency() > 0.2,
            "{s:?}: {}",
            a.efficiency()
        );
        let g1 = strength::guide(s.fibre, s.construction.kind, s.diameter).unwrap();
        let g2 = strength::guide(s.fibre, s.construction.kind, big.diameter).unwrap();
        assert!((g2 / g1 - 2.25).abs() < 1e-9);
    }
}

#[test]
fn a_fall_on_a_rope_is_caught_above_the_weight_or_breaks_it() {
    use strandwright::elastic::{self, Curve};
    let mut rng = Rng::new(48_006);
    for _ in 0..CASES {
        let c = Curve::new(
            rng.range(1e3, 1e5),
            rng.range(0.03, 0.3),
            rng.range(0.6, 1.0),
        )
        .unwrap();
        let mass = rng.range(10.0, 300.0);
        let w = mass * strandwright::units::G;
        let caught = elastic::arrest(&c, rng.range(1.0, 50.0), mass, rng.range(0.0, 5.0)).unwrap();
        if let Some(peak) = caught {
            assert!(peak >= w - 1e-6 && peak <= c.breaking + 1e-6);
        }
    }
}

#[test]
fn dates_round_trip_through_their_numbers() {
    use strandwright::date::Date;
    let mut rng = Rng::new(48_007);
    for _ in 0..CASES {
        let n = rng.int(0, 200_000) as i64 - 100_000;
        let d = Date::from_number(n);
        assert_eq!(Date::parse(&d.to_string()).unwrap().number(), n);
        let k = rng.int(0, 900) as i64;
        assert_eq!(d.days_until(&d.add_days(k)), k);
    }
}
