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
