use strandwright::numeric;
use strandwright::Error;

#[test]
fn brent_finds_a_root_inside_its_bracket() {
    let r = numeric::root("cube root of two", |x| x * x * x - 2.0, 0.0, 2.0).unwrap();
    assert!((r - 2f64.cbrt()).abs() < 1e-10);
    let r = numeric::root("cosine", f64::cos, 0.0, 3.0).unwrap();
    assert!((r - std::f64::consts::FRAC_PI_2).abs() < 1e-10);
}

#[test]
fn brent_returns_an_end_that_is_already_a_root() {
    assert_eq!(numeric::root("end", |x| x - 1.0, 1.0, 5.0).unwrap(), 1.0);
    assert_eq!(numeric::root("end", |x| x - 5.0, 1.0, 5.0).unwrap(), 5.0);
}

#[test]
fn brent_refuses_a_bracket_without_a_sign_change() {
    match numeric::root("square", |x| x * x + 1.0, -1.0, 1.0) {
        Err(Error::Range(m)) => assert!(m.contains("no answer")),
        other => panic!("{other:?}"),
    }
    assert!(numeric::root("nan", |_| f64::NAN, 0.0, 1.0).is_err());
}

#[test]
fn root_above_widens_until_it_brackets() {
    let r = numeric::root_above("big", |x| x - 1000.0, 0.0, 1.0).unwrap();
    assert!((r - 1000.0).abs() < 1e-8);
    let r = numeric::root_above("below", |x| x + 50.0, -60.0, -59.0).unwrap();
    assert!((r + 50.0).abs() < 1e-8);
    assert!(numeric::root_above("never", |_| 1.0, 0.0, 1.0).is_err());
}

#[test]
fn interpolation_is_straight_and_held_at_the_ends() {
    let xs = [0.0, 10.0, 20.0];
    let ys = [1.0, 3.0, 2.0];
    assert_eq!(numeric::interpolate(&xs, &ys, -5.0), 1.0);
    assert_eq!(numeric::interpolate(&xs, &ys, 5.0), 2.0);
    assert_eq!(numeric::interpolate(&xs, &ys, 15.0), 2.5);
    assert_eq!(numeric::interpolate(&xs, &ys, 25.0), 2.0);
    assert_eq!(numeric::interpolate(&xs, &ys, 10.0), 3.0);
}

#[test]
fn rising_check_names_the_table() {
    assert!(numeric::check_rising("t", &[1.0, 2.0]).is_ok());
    match numeric::check_rising("the twist table", &[1.0, 1.0]) {
        Err(Error::Spec(m)) => assert!(m.contains("the twist table")),
        other => panic!("{other:?}"),
    }
    assert!(numeric::check_rising("empty", &[]).is_err());
}

#[test]
fn simpson_is_exact_for_cubics() {
    let v = numeric::simpson(|x| x * x * x - x, 0.0, 2.0, 2);
    assert!((v - 2.0).abs() < 1e-12);
    let v = numeric::simpson(f64::sin, 0.0, std::f64::consts::PI, 3);
    assert!((v - 2.0).abs() < 1e-2);
    let v = numeric::simpson(f64::sin, 0.0, std::f64::consts::PI, 64);
    assert!((v - 2.0).abs() < 1e-6);
}

#[test]
fn trapezium_and_linspace() {
    let xs = numeric::linspace(0.0, 1.0, 11);
    assert_eq!(xs.len(), 11);
    assert_eq!(xs[10], 1.0);
    let ys: Vec<f64> = xs.iter().map(|x| 2.0 * x).collect();
    assert!((numeric::trapezium(&xs, &ys) - 1.0).abs() < 1e-12);
    assert!(numeric::linspace(0.0, 1.0, 0).is_empty());
    assert_eq!(numeric::linspace(3.0, 9.0, 1), vec![3.0]);
}

#[test]
fn maximise_finds_a_flat_topped_peak() {
    let x = numeric::maximise(|x| -(x - 0.3).powi(4), 0.0, 1.0, 20);
    assert!((x - 0.3).abs() < 1e-2);
    let x = numeric::maximise(|x| -(x - 2.0).powi(2), 0.0, 1.0, 10);
    assert!((x - 1.0).abs() < 1e-6, "held at the upper end, got {x}");
}

#[test]
fn a_line_fits_exactly_through_a_line() {
    let (m, c, r2) = numeric::fit_line(&[1.0, 2.0, 3.0], &[5.0, 7.0, 9.0]).unwrap();
    assert!((m - 2.0).abs() < 1e-12 && (c - 3.0).abs() < 1e-12 && (r2 - 1.0).abs() < 1e-12);
    let (_, _, r2) = numeric::fit_line(&[1.0, 2.0, 3.0, 4.0], &[1.0, 3.0, 2.0, 4.0]).unwrap();
    assert!(r2 > 0.5 && r2 < 1.0);
    assert!(numeric::fit_line(&[1.0], &[1.0]).is_err());
    assert!(numeric::fit_line(&[2.0, 2.0], &[1.0, 3.0]).is_err());
}

#[test]
fn convert_finds_the_dimension_and_unit() {
    use strandwright::units::{self, Dimension};
    let (v, d) = units::convert("120 fathom", "m").unwrap();
    assert_eq!(d, Dimension::Length);
    assert!((v - 219.456).abs() < 1e-9);
    let (v, d) = units::convert("125 tex", "Nm").unwrap();
    assert_eq!(d, Dimension::LinearDensity);
    assert!((v - 8.0).abs() < 1e-12);
    let (v, _) = units::convert("1 tonf", "kN").unwrap();
    assert!((v - 9.964).abs() < 1e-3);
    assert!(units::convert("3 m", "kg").is_err());
    assert!(matches!(
        units::convert("3 bananas", "m"),
        Err(Error::Unit { .. })
    ));
    assert!(units::convert("0 tex", "Nm").is_err());
}

#[test]
fn gamma_and_the_incomplete_beta() {
    // gamma(5) is 24 and gamma(1/2) root pi
    assert!((numeric::ln_gamma(5.0) - 24f64.ln()).abs() < 1e-10);
    assert!((numeric::ln_gamma(0.5) - std::f64::consts::PI.sqrt().ln()).abs() < 1e-10);
    // I_x(1, 1) is x, and I_x(a, b) + I_(1-x)(b, a) is one
    assert!((numeric::incomplete_beta(1.0, 1.0, 0.3) - 0.3).abs() < 1e-12);
    let s = numeric::incomplete_beta(2.5, 4.0, 0.35) + numeric::incomplete_beta(4.0, 2.5, 0.65);
    assert!((s - 1.0).abs() < 1e-10);
    assert_eq!(numeric::incomplete_beta(2.0, 3.0, 0.0), 0.0);
    assert_eq!(numeric::incomplete_beta(2.0, 3.0, 1.0), 1.0);
}

#[test]
fn students_t_matches_its_tables() {
    // t = 2.228 with 10 degrees of freedom leaves five per cent in the two tails
    assert!((numeric::t_two_sided(2.228, 10.0) - 0.05).abs() < 1e-3);
    assert!((numeric::t_two_sided(1.96, 1e6) - 0.05).abs() < 1e-3);
    assert!((numeric::t_two_sided(0.0, 5.0) - 1.0).abs() < 1e-12);
}
