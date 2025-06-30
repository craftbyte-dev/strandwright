use strandwright::breaks::{self, Place, Summary};

const RECORD: &str = "\
sample,gauge,load,place,stretch
# a comment line is skipped
S1,1.5 m,38.2 kN,free,14%
S2,1.5 m,36.9 kN,jaw,13%
S3,1.5 m,39.0 kN,free,210 mm
S4,1.5 m,33.5 kN,splice,
S5,1.5 m,37.6 kN,free,13.5%
";

#[test]
fn a_record_reads_with_its_units() {
    let t = breaks::parse(RECORD).unwrap();
    assert_eq!(t.len(), 5);
    assert_eq!(t[0].sample, "S1");
    assert_eq!(t[0].load, 38_200.0);
    assert_eq!(t[1].place, Place::Jaw);
    assert_eq!(t[0].stretch, Some(0.14));
    assert!((t[2].stretch.unwrap() - 0.14).abs() < 1e-12);
    assert_eq!(t[3].stretch, None);
    assert_eq!(t[4].gauge, Some(1.5));
}

#[test]
fn columns_are_found_by_name_in_any_order() {
    let t = breaks::parse("place,load\njaw,5 kN\n,6 kN\n").unwrap();
    assert_eq!(t[0].place, Place::Jaw);
    assert_eq!(t[1].place, Place::Free);
    assert_eq!(t[1].sample, "2");
}

#[test]
fn bad_records_name_the_line() {
    let e = breaks::parse("sample,load\nA,5 kN\nB,lots\n")
        .unwrap_err()
        .to_string();
    assert!(e.contains("line 3"), "{e}");
    assert!(breaks::parse("").is_err());
    assert!(breaks::parse("sample,load\n").is_err());
    assert!(breaks::parse("sample,gauge\nA,1 m\n").is_err());
    assert!(breaks::parse("load,place\n5 kN,sky\n").is_err());
    assert!(
        breaks::parse("load,stretch\n5 kN,20 mm\n").is_err(),
        "a length stretch needs a gauge"
    );
    assert!(breaks::read(std::path::Path::new("no/such.csv")).is_err());
}

#[test]
fn summary_statistics() {
    let s = Summary::of(&[10.0, 12.0, 14.0]).unwrap();
    assert_eq!(s.count, 3);
    assert_eq!(s.mean, 12.0);
    assert!((s.sd - 2.0).abs() < 1e-12);
    assert!((s.cv() - 2.0 / 12.0).abs() < 1e-12);
    assert_eq!((s.least, s.most), (10.0, 14.0));
    assert_eq!(Summary::of(&[5.0]).unwrap().sd, 0.0);
    assert!(Summary::of(&[]).is_none());
}

#[test]
fn loads_by_where_they_broke() {
    let t = breaks::parse(RECORD).unwrap();
    assert_eq!(
        breaks::loads_at(&t, Place::Free),
        vec![38_200.0, 39_000.0, 37_600.0]
    );
    assert_eq!(breaks::loads_at(&t, Place::Splice), vec![33_500.0]);
}

#[test]
fn a_wild_break_is_an_outlier() {
    let mut text = String::from("load\n");
    for _ in 0..20 {
        text.push_str("40 kN\n41 kN\n");
    }
    text.push_str("20 kN\n");
    let t = breaks::parse(&text).unwrap();
    let o = breaks::outliers(&t);
    assert_eq!(o.len(), 1);
    assert_eq!(o[0].load, 20_000.0);
    assert!(breaks::outliers(&breaks::parse("load\n5 kN\n5 kN\n").unwrap()).is_empty());
}

#[test]
fn places_read() {
    assert_eq!(Place::parse("Grip").unwrap(), Place::Jaw);
    assert_eq!(Place::parse("eye").unwrap(), Place::Splice);
    assert!(Place::parse("roof").is_err());
    assert_eq!(Place::Free.name(), "free");
}

use strandwright::breaks::Weibull;

#[test]
fn tolerance_factors_follow_the_table() {
    assert_eq!(breaks::tolerance_factor(1), None);
    assert!((breaks::tolerance_factor(5).unwrap() - 4.203).abs() < 1e-12);
    assert!((breaks::tolerance_factor(30).unwrap() - 2.220).abs() < 1e-12);
    let k11 = breaks::tolerance_factor(11).unwrap();
    assert!(k11 < 2.911 && k11 > 2.736);
    let big = breaks::tolerance_factor(1_000_000).unwrap();
    assert!((big - 1.645).abs() < 0.01, "{big}");
    let ks: Vec<f64> = (2..200)
        .map(|n| breaks::tolerance_factor(n).unwrap())
        .collect();
    assert!(ks.windows(2).all(|w| w[1] <= w[0]));
}

#[test]
fn characteristic_strength_sits_below_the_mean() {
    let t = breaks::parse("load\n40 kN\n42 kN\n41 kN\n39 kN\n43 kN\n").unwrap();
    let c = breaks::characteristic(&t).unwrap();
    let s = Summary::of(&breaks::loads_at(&t, Place::Free)).unwrap();
    assert!((c - (s.mean - 4.203 * s.sd)).abs() < 1e-6);
    assert!(c < s.least);
}

#[test]
fn jaw_breaks_make_up_a_short_sample() {
    let t = breaks::parse("load,place\n40 kN,free\n41 kN,free\n39 kN,jaw\n").unwrap();
    assert!(breaks::characteristic(&t).is_some());
    let only = breaks::parse("load,place\n40 kN,splice\n").unwrap();
    assert!(breaks::characteristic(&only).is_none());
}

#[test]
fn weibull_recovers_a_known_distribution() {
    // the loads at the median ranks of a Weibull of shape 20 and scale 40 kN
    let (m, eta) = (20.0f64, 40_000.0f64);
    let n = 12;
    let loads: Vec<f64> = (1..=n)
        .map(|i| {
            let f = (i as f64 - 0.3) / (n as f64 + 0.4);
            eta * (-(1.0f64 - f).ln()).powf(1.0 / m)
        })
        .collect();
    let w = Weibull::fit(&loads).unwrap();
    assert!((w.shape - m).abs() < 1e-6, "{w:?}");
    assert!((w.scale - eta).abs() < 1e-3);
    assert!((w.fit - 1.0).abs() < 1e-9);
    assert!((w.share_below(w.quantile(0.01)) - 0.01).abs() < 1e-12);
    assert!((w.share_below(eta) - (1.0 - (-1.0f64).exp())).abs() < 1e-12);
}

#[test]
fn weibull_needs_spread() {
    assert!(Weibull::fit(&[1.0, 2.0]).is_err());
    assert!(Weibull::fit(&[5.0, 5.0, 5.0]).is_err());
}

#[test]
fn a_verdict_against_a_minimum() {
    let t = breaks::parse(RECORD).unwrap();
    let pass = breaks::verdict(&t, 30_000.0);
    assert!(pass.passes() && pass.short.is_empty());
    let fail = breaks::verdict(&t, 37_000.0);
    assert!(!fail.every_break);
    assert_eq!(fail.short, vec!["S2"]);
    assert!(!fail.passes());
    // the splice break of 33.5 kN does not count against the rope
    assert!(breaks::verdict(&t, 34_000.0).every_break);
}

#[test]
fn weibull_points_lie_on_the_fitted_line_for_a_weibull_sample() {
    let (m, eta) = (15.0f64, 30_000.0f64);
    let loads: Vec<f64> = (1..=10)
        .map(|i| {
            let f = (i as f64 - 0.3) / 10.4;
            eta * (-(1.0f64 - f).ln()).powf(1.0 / m)
        })
        .collect();
    for (x, y) in breaks::weibull_points(&loads) {
        assert!((y - m * (x - eta.ln())).abs() < 1e-9);
    }
    let svg = breaks::weibull_chart("plot", &loads).unwrap();
    assert_eq!(svg.matches("<polyline").count(), 2);
    assert!(breaks::weibull_chart("plot", &[1.0, 2.0]).is_err());
}

#[test]
fn weibull_points_rise_in_both_directions_whatever_the_order_given() {
    let pts = breaks::weibull_points(&[42.0, 38.0, 40.0, 39.5, 41.0]);
    assert_eq!(pts.len(), 5);
    for w in pts.windows(2) {
        assert!(w[1].0 >= w[0].0 && w[1].1 > w[0].1, "{pts:?}");
    }
    assert!((pts[0].0 - 38f64.ln()).abs() < 1e-12);
}

#[test]
fn two_records_compared() {
    let a = breaks::parse("load\n40 kN\n41 kN\n39 kN\n40.5 kN\n39.5 kN\n").unwrap();
    let b = breaks::parse("load\n44 kN\n45 kN\n43 kN\n44.5 kN\n43.5 kN\n").unwrap();
    let c = breaks::compare(&a, &b).unwrap();
    assert!((c.difference - 4000.0).abs() < 1e-6);
    assert!(c.t > 5.0 && c.p < 0.001, "{c:?}");
    assert!((c.df - 8.0).abs() < 1e-9);
    let same = breaks::compare(&a, &a).unwrap();
    assert!(same.t.abs() < 1e-12 && (same.p - 1.0).abs() < 1e-9);
    let flat = breaks::parse("load\n40 kN\n40 kN\n").unwrap();
    assert_eq!(breaks::compare(&flat, &flat).unwrap().p, 1.0);
    let one = breaks::parse("load\n40 kN\n").unwrap();
    assert!(breaks::compare(&one, &a).is_err());
    let jaws = breaks::parse("load,place\n40 kN,jaw\n41 kN,jaw\n").unwrap();
    assert!(breaks::compare(&jaws, &a).is_err());
}
