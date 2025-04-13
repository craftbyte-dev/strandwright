use strandwright::date::{self, Date};

#[test]
fn dates_read_and_print() {
    let d = Date::parse("2025-05-20").unwrap();
    assert_eq!(d, Date::new(2025, 5, 20).unwrap());
    assert_eq!(d.to_string(), "2025-05-20");
    for bad in [
        "2025-5-20",
        "20/05/2025",
        "2025-02-30",
        "2025-13-01",
        "year-01-01",
        "",
    ] {
        assert!(Date::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn leap_years() {
    assert!(date::is_leap(2024) && date::is_leap(2000));
    assert!(!date::is_leap(1900) && !date::is_leap(2025));
    assert_eq!(date::days_in_month(2024, 2), 29);
    assert_eq!(date::days_in_month(2025, 2), 28);
    assert_eq!(date::days_in_month(2025, 13), 0);
}

#[test]
fn day_numbers_round_trip() {
    assert_eq!(Date::new(1970, 1, 1).unwrap().number(), 0);
    assert_eq!(Date::new(2000, 3, 1).unwrap().number(), 11_017);
    assert_eq!(Date::new(1969, 12, 31).unwrap().number(), -1);
    for n in (-800_000..800_000).step_by(997) {
        assert_eq!(Date::from_number(n).number(), n);
    }
}

#[test]
fn adding_days_crosses_months_and_years() {
    let d = Date::new(2024, 12, 30).unwrap();
    assert_eq!(d.add_days(3), Date::new(2025, 1, 2).unwrap());
    assert_eq!(
        Date::new(2024, 3, 1).unwrap().add_days(-1),
        Date::new(2024, 2, 29).unwrap()
    );
    assert_eq!(d.days_until(&Date::new(2025, 1, 2).unwrap()), 3);
    assert_eq!(Date::new(2025, 1, 2).unwrap().days_until(&d), -3);
}

#[test]
fn weekdays_and_working_days() {
    // 2025-05-20 was a Tuesday
    let tue = Date::new(2025, 5, 20).unwrap();
    assert_eq!(date::WEEKDAYS[tue.weekday()], "Tue");
    let sat = Date::new(2025, 5, 24).unwrap();
    assert!(sat.is_weekend());
    assert_eq!(sat.working_day(), Date::new(2025, 5, 26).unwrap());
    assert_eq!(tue.working_day(), tue);
}
