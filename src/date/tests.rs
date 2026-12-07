use super::*;

fn d(year: i32, month: u32, day: u32) -> Date {
    Date::new(year, month, day).expect("data válida no teste")
}

fn at(date: Date, hour: u32, minute: u32) -> DateTime {
    DateTime::new(date, hour, minute)
}

#[test]
fn leap_years_follow_the_gregorian_rule() {
    assert!(is_leap_year(2024));
    assert!(is_leap_year(2000));
    assert!(is_leap_year(2400));
    assert!(!is_leap_year(1900));
    assert!(!is_leap_year(2100));
    assert!(!is_leap_year(2026));
}

#[test]
fn month_lengths() {
    assert_eq!(days_in_month(2026, 1), 31);
    assert_eq!(days_in_month(2026, 2), 28);
    assert_eq!(days_in_month(2024, 2), 29);
    assert_eq!(days_in_month(1900, 2), 28);
    assert_eq!(days_in_month(2000, 2), 29);
    assert_eq!(days_in_month(2026, 4), 30);
    assert_eq!(days_in_month(2026, 12), 31);
}

#[test]
fn rejects_dates_that_do_not_exist() {
    assert_eq!(Date::new(2026, 2, 29), None);
    assert!(Date::new(2024, 2, 29).is_some());
    assert_eq!(Date::new(2026, 13, 1), None);
    assert_eq!(Date::new(2026, 0, 1), None);
    assert_eq!(Date::new(2026, 4, 31), None);
    assert_eq!(Date::new(2026, 1, 0), None);
}

#[test]
fn days_since_epoch() {
    assert_eq!(d(1970, 1, 1).to_days(), 0);
    assert_eq!(d(1969, 12, 31).to_days(), -1);
    assert_eq!(d(2000, 1, 1).to_days(), 10957);
    assert_eq!(d(2026, 12, 6).to_days(), 20793);
    assert_eq!(Date::from_days(20794), d(2026, 12, 7));
    assert_eq!(Date::from_days(-1), d(1969, 12, 31));
}

#[test]
fn days_round_trip() {
    for n in (-800_000i64..800_000).step_by(97) {
        assert_eq!(Date::from_days(n).to_days(), n, "dia {n}");
    }
}

#[test]
fn weekday_counts_from_sunday() {
    assert_eq!(d(1970, 1, 1).weekday(), 4); // quinta
    assert_eq!(d(2026, 12, 6).weekday(), 0); // domingo
    assert_eq!(d(2026, 12, 7).weekday(), 1); // segunda
    assert_eq!(d(2000, 1, 1).weekday(), 6); // sábado
    assert_eq!(d(2024, 2, 29).weekday(), 4); // quinta
    assert_eq!(d(1969, 12, 31).weekday(), 3); // quarta
}

#[test]
fn adds_days_across_months_and_years() {
    assert_eq!(d(2026, 12, 31).add_days(1), d(2027, 1, 1));
    assert_eq!(d(2024, 2, 28).add_days(1), d(2024, 2, 29));
    assert_eq!(d(2026, 3, 1).add_days(-1), d(2026, 2, 28));
    assert_eq!(d(2026, 12, 7).add_days(0), d(2026, 12, 7));
}

#[test]
fn adds_months_exactly_or_clamped() {
    assert_eq!(d(2026, 1, 31).add_months_exact(1), None);
    assert_eq!(d(2026, 1, 31).add_months_clamped(1), d(2026, 2, 28));
    assert_eq!(d(2026, 11, 15).add_months_exact(3), Some(d(2027, 2, 15)));
    assert_eq!(d(2026, 1, 15).add_months_clamped(-1), d(2025, 12, 15));
    assert_eq!(d(2024, 2, 29).add_months_exact(12), None);
    assert_eq!(d(2024, 2, 29).add_months_exact(48), Some(d(2028, 2, 29)));
}

#[test]
fn parses_and_formats_dates() {
    assert_eq!(Date::parse_compact("20261207"), Some(d(2026, 12, 7)));
    assert_eq!(Date::parse_compact("2026127"), None);
    assert_eq!(Date::parse_compact("20261307"), None);
    assert_eq!(Date::parse_compact("2026120a"), None);
    assert_eq!(Date::parse_compact("2026+207"), None);
    assert_eq!(d(2026, 1, 5).to_compact(), "20260105");
    assert_eq!(Date::parse_iso("2026-12-07"), Some(d(2026, 12, 7)));
    assert_eq!(Date::parse_iso("2026-02-30"), None);
    assert_eq!(Date::parse_iso("2026/12/07"), None);
    assert_eq!(Date::parse_iso("2026-1é-07"), None);
    assert_eq!(d(2026, 1, 5).to_iso(), "2026-01-05");
}

#[test]
fn parses_and_formats_date_times() {
    let expected = at(d(2026, 12, 7), 14, 30);
    assert_eq!(DateTime::parse_compact("20261207T143000"), Some(expected));
    assert_eq!(DateTime::parse_compact("20261207T1430"), Some(expected));
    assert_eq!(DateTime::parse_compact("20261207T2500"), None);
    assert_eq!(DateTime::parse_compact("20261207T1460"), None);
    assert_eq!(DateTime::parse_compact("20261207"), None);
    assert_eq!(at(d(2026, 12, 7), 9, 5).to_compact(), "20261207T090500");
    assert_eq!(at(d(2026, 12, 7), 9, 5).to_iso(), "2026-12-07T09:05");
    assert_eq!(DateTime::parse_iso("2026-12-07T09:05"), Some(at(d(2026, 12, 7), 9, 5)));
    assert_eq!(DateTime::parse_iso("2026-12-07T9:05"), None);
    assert_eq!(DateTime::parse_iso("2026-12-07 09:05"), None);
}

#[test]
fn minute_arithmetic_crosses_days() {
    assert_eq!(at(d(2026, 12, 31), 23, 30).add_minutes(45), at(d(2027, 1, 1), 0, 15));
    assert_eq!(at(d(2026, 12, 7), 0, 10).add_minutes(-20), at(d(2026, 12, 6), 23, 50));
    assert_eq!(DateTime::from_minutes(-1), at(d(1969, 12, 31), 23, 59));
    assert_eq!(at(d(1970, 1, 2), 1, 1).to_minutes(), 1440 + 61);
    assert!(at(d(2026, 12, 7), 9, 0) < at(d(2026, 12, 7), 9, 1));
    assert!(at(d(2026, 12, 6), 23, 0) < at(d(2026, 12, 7), 0, 0));
}

#[test]
fn utc_zone_is_plain_arithmetic() {
    assert_eq!(Utc.to_unix(at(d(2026, 12, 6), 20, 45)), 1_796_589_900);
    assert_eq!(Utc.from_unix(1_796_589_902), at(d(2026, 12, 6), 20, 45));
    assert_eq!(Utc.from_unix(-60), at(d(1969, 12, 31), 23, 59));
}
