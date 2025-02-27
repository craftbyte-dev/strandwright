use strandwright::packing;

#[test]
fn rings_hold_six_twelve_eighteen() {
    let caps: Vec<usize> = (0..6).map(packing::ring_capacity).collect();
    assert_eq!(caps, vec![1, 6, 12, 18, 25, 31]);
}

#[test]
fn rings_needed_for_a_count() {
    assert_eq!(packing::rings_for(1), 1);
    assert_eq!(packing::rings_for(7), 2);
    assert_eq!(packing::rings_for(8), 3);
    assert_eq!(packing::rings_for(19), 3);
    assert_eq!(packing::rings_for(20), 4);
    assert_eq!(packing::rings_for(0), 0);
}

#[test]
fn a_full_plate_fills_every_ring() {
    assert_eq!(packing::plate(19).unwrap(), vec![1, 6, 12]);
    assert_eq!(packing::plate(7).unwrap(), vec![1, 6]);
    assert_eq!(packing::plate(1).unwrap(), vec![1]);
}

#[test]
fn a_part_plate_shares_yarns_by_ring_size() {
    for yarns in 1..200 {
        let p = packing::plate(yarns).unwrap();
        assert_eq!(p.iter().sum::<usize>(), yarns, "{yarns}");
        for (ring, &n) in p.iter().enumerate() {
            assert!(
                n <= packing::ring_capacity(ring),
                "{yarns}: ring {ring} holds {n}"
            );
        }
    }
    let p = packing::plate(30).unwrap();
    assert_eq!(p.len(), 4);
    assert!(p[3] > p[2] && p[2] > p[1], "{p:?}");
}

#[test]
fn a_plate_needs_a_yarn() {
    assert!(packing::plate(0).is_err());
}

#[test]
fn holes_lie_on_their_rings() {
    let pitch = 0.004;
    let h = packing::holes(19, pitch).unwrap();
    assert_eq!(h.len(), 19);
    assert_eq!(h[0], (0.0, 0.0));
    for &(x, y) in &h[1..7] {
        assert!(((x * x + y * y).sqrt() - pitch).abs() < 1e-12);
    }
    for &(x, y) in &h[7..] {
        assert!(((x * x + y * y).sqrt() - 2.0 * pitch).abs() < 1e-12);
    }
    assert!(packing::holes(19, 0.0).is_err());
}

#[test]
fn strand_diameter_from_its_fibre() {
    // 120 ktex of manila at 0.6 in the yarn, yarns straight: 80 mm2 of fibre over 0.54
    let d = packing::strand_diameter(120_000.0, 1500.0, 0.6, 0.0).unwrap();
    let area = std::f64::consts::PI * d * d / 4.0;
    assert!((area - 80e-6 / 0.54).abs() < 1e-9, "{area}");
    let oblique = packing::strand_diameter(120_000.0, 1500.0, 0.6, 0.3).unwrap();
    assert!(oblique > d);
    assert!(packing::strand_diameter(0.0, 1500.0, 0.6, 0.0).is_err());
}

#[test]
fn three_strands_make_a_rope_about_two_and_a_sixth_wide() {
    let d = packing::rope_diameter(3, 1.0, 0.0).unwrap();
    assert!((d - (1.0 + 2.0 / 3f64.sqrt())).abs() < 1e-12);
    let laid = packing::rope_diameter(3, 1.0, 32f64.to_radians()).unwrap();
    assert!(laid > d);
}

#[test]
fn a_four_strand_rope_needs_a_heart() {
    let h = packing::heart_diameter(4, 1.0, 0.0).unwrap();
    assert!((h - (2f64.sqrt() - 1.0)).abs() < 1e-12);
    // three strands leave a narrow gap that is left empty
    let gap = packing::heart_diameter(3, 1.0, 0.0).unwrap();
    assert!((gap - (2.0 / 3f64.sqrt() - 1.0)).abs() < 1e-12);
}

#[test]
fn a_rope_fills_most_of_its_circle() {
    let f = packing::rope_fill(3, 1.0, 30f64.to_radians()).unwrap();
    assert!((0.6..0.8).contains(&f), "{f}");
    assert!(packing::rope_fill(1, 1.0, 0.3).is_err());
}
