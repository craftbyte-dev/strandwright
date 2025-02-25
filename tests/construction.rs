use strandwright::construction::{Construction, Kind};
use strandwright::yarn::Hand;

#[test]
fn constructions_read_by_trade_names() {
    assert_eq!(Kind::parse("Hawser Laid").unwrap(), Kind::Hawser);
    assert_eq!(Kind::parse("3 strand").unwrap(), Kind::Hawser);
    assert_eq!(Kind::parse("four strand").unwrap(), Kind::Shroud);
    assert_eq!(Kind::parse("water laid").unwrap(), Kind::Cable);
    assert!(Kind::parse("braided").is_err());
}

#[test]
fn strands_and_hearts() {
    assert_eq!(Kind::Hawser.strands(), 3);
    assert_eq!(Kind::Shroud.strands(), 4);
    assert_eq!(Kind::Cable.strands(), 3);
    assert!(Kind::Shroud.has_heart());
    assert!(!Kind::Hawser.has_heart());
    for k in Kind::ALL {
        assert_eq!(Kind::parse(k.name()).unwrap(), k);
        assert!(!k.note().is_empty());
    }
}

#[test]
fn a_cable_has_one_stage_more() {
    let names: Vec<&str> = Kind::Cable.stages().iter().map(|s| s.0).collect();
    assert_eq!(names, vec!["yarn", "strand", "hawser", "cable"]);
    let names: Vec<&str> = Kind::Hawser.stages().iter().map(|s| s.0).collect();
    assert_eq!(names, vec!["yarn", "strand", "rope"]);
    assert_eq!(Kind::Cable.stages()[3].1, Some(3));
    assert_eq!(Kind::Shroud.stages()[2].1, Some(4));
}

#[test]
fn a_right_laid_hawser_is_z_s_z() {
    let c = Construction::usual(Kind::Hawser);
    assert_eq!(c.lay, Hand::Z);
    assert_eq!(c.hands(), vec![Hand::Z, Hand::S, Hand::Z]);
    assert_eq!(c.yarn_hand(), Hand::Z);
}

#[test]
fn a_cable_is_laid_left_handed() {
    let c = Construction::usual(Kind::Cable);
    assert_eq!(c.lay, Hand::S);
    assert_eq!(c.hands(), vec![Hand::Z, Hand::S, Hand::Z, Hand::S]);
}

#[test]
fn a_left_laid_hawser_reverses_every_stage() {
    let c = Construction {
        kind: Kind::Hawser,
        lay: Hand::S,
    };
    assert_eq!(c.hands(), vec![Hand::S, Hand::Z, Hand::S]);
}

#[test]
fn every_stage_turns_against_the_one_before() {
    for kind in Kind::ALL {
        for lay in [Hand::Z, Hand::S] {
            let hands = Construction { kind, lay }.hands();
            for w in hands.windows(2) {
                assert_eq!(w[0], w[1].opposite(), "{kind:?} {lay:?}");
            }
            assert_eq!(*hands.last().unwrap(), lay);
        }
    }
}

#[test]
fn descriptions_name_every_stage() {
    let d = Construction::usual(Kind::Hawser).describe();
    assert_eq!(d, "hawser laid, Z (right hand); yarn Z, strand S, rope Z");
    let d = Construction::usual(Kind::Cable).describe();
    assert!(d.starts_with("cable laid, S (left hand)"), "{d}");
    assert!(d.ends_with("hawser Z, cable S"), "{d}");
}
