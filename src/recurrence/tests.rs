use super::*;
use crate::date::{Date, DateTime};
use crate::event::{Event, Frequency, Recurrence};

fn d(year: i32, month: u32, day: u32) -> Date {
    Date::new(year, month, day).expect("data válida no teste")
}

fn at(date: Date, hour: u32, minute: u32) -> DateTime {
    DateTime::new(date, hour, minute)
}

fn rule(frequency: Frequency, interval: u32) -> Recurrence {
    Recurrence { frequency, interval, count: None, until: None }
}

fn event(uid: &str, start: DateTime, minutes: i64, recurrence: Option<Recurrence>) -> Event {
    Event {
        uid: uid.into(),
        summary: uid.into(),
        location: String::new(),
        description: String::new(),
        start,
        end: start.add_minutes(minutes),
        all_day: false,
        recurrence,
        reminder: None,
        extra: Vec::new(),
    }
}

fn all_day(uid: &str, first: Date, days: i64) -> Event {
    Event {
        all_day: true,
        ..event(uid, DateTime::at_midnight(first), days * 1440, None)
    }
}

fn start_dates(occurrences: &[Occurrence]) -> Vec<Date> {
    occurrences.iter().map(|o| o.start.date).collect()
}

#[test]
fn single_event_only_inside_its_day() {
    let e = event("a", at(d(2026, 12, 7), 14, 0), 60, None);
    let found = expand(&e, d(2026, 12, 7), d(2026, 12, 7));
    assert_eq!(found, vec![Occurrence { start: at(d(2026, 12, 7), 14, 0), end: at(d(2026, 12, 7), 15, 0) }]);
    assert!(expand(&e, d(2026, 12, 8), d(2026, 12, 31)).is_empty());
    assert!(expand(&e, d(2026, 12, 1), d(2026, 12, 6)).is_empty());
}

#[test]
fn daily_repeats_inside_the_window() {
    let e = event("a", at(d(2026, 12, 1), 9, 0), 30, Some(rule(Frequency::Daily, 1)));
    let found = expand(&e, d(2026, 12, 5), d(2026, 12, 7));
    assert_eq!(start_dates(&found), vec![d(2026, 12, 5), d(2026, 12, 6), d(2026, 12, 7)]);
    assert!(found.iter().all(|o| o.start.hour == 9 && o.end.minute == 30));
}

#[test]
fn weekly_with_interval() {
    let e = event("a", at(d(2026, 12, 1), 19, 0), 60, Some(rule(Frequency::Weekly, 2)));
    let found = expand(&e, d(2026, 12, 1), d(2026, 12, 31));
    assert_eq!(start_dates(&found), vec![d(2026, 12, 1), d(2026, 12, 15), d(2026, 12, 29)]);
}

#[test]
fn monthly_skips_months_without_that_day() {
    let e = event("a", at(d(2026, 1, 31), 10, 0), 60, Some(rule(Frequency::Monthly, 1)));
    let found = expand(&e, d(2026, 1, 1), d(2026, 6, 30));
    assert_eq!(start_dates(&found), vec![d(2026, 1, 31), d(2026, 3, 31), d(2026, 5, 31)]);
}

#[test]
fn yearly_on_leap_day_only_in_leap_years() {
    let e = Event { recurrence: Some(rule(Frequency::Yearly, 1)), ..all_day("a", d(2024, 2, 29), 1) };
    let found = expand(&e, d(2024, 1, 1), d(2032, 12, 31));
    assert_eq!(start_dates(&found), vec![d(2024, 2, 29), d(2028, 2, 29), d(2032, 2, 29)]);
}

#[test]
fn count_includes_occurrences_before_the_window() {
    let limited = Recurrence { count: Some(3), ..rule(Frequency::Daily, 1) };
    let e = event("a", at(d(2026, 12, 1), 8, 0), 60, Some(limited));
    assert_eq!(start_dates(&expand(&e, d(2026, 12, 1), d(2026, 12, 31))), vec![d(2026, 12, 1), d(2026, 12, 2), d(2026, 12, 3)]);
    assert_eq!(start_dates(&expand(&e, d(2026, 12, 3), d(2026, 12, 31))), vec![d(2026, 12, 3)]);
}

#[test]
fn count_skips_invalid_dates_without_counting_them() {
    let limited = Recurrence { count: Some(2), ..rule(Frequency::Monthly, 1) };
    let e = event("a", at(d(2026, 1, 31), 8, 0), 60, Some(limited));
    assert_eq!(start_dates(&expand(&e, d(2026, 1, 1), d(2026, 12, 31))), vec![d(2026, 1, 31), d(2026, 3, 31)]);
}

#[test]
fn until_is_inclusive() {
    let limited = Recurrence { until: Some(d(2026, 12, 15)), ..rule(Frequency::Weekly, 1) };
    let e = event("a", at(d(2026, 12, 1), 8, 0), 60, Some(limited));
    assert_eq!(
        start_dates(&expand(&e, d(2026, 11, 1), d(2027, 1, 31))),
        vec![d(2026, 12, 1), d(2026, 12, 8), d(2026, 12, 15)]
    );
}

#[test]
fn event_crossing_midnight_appears_on_the_next_day() {
    let e = event("a", at(d(2026, 11, 30), 22, 0), 240, None);
    assert_eq!(expand(&e, d(2026, 12, 1), d(2026, 12, 1)).len(), 1);
    assert_eq!(expand(&e, d(2026, 11, 30), d(2026, 11, 30)).len(), 1);
    assert!(expand(&e, d(2026, 12, 2), d(2026, 12, 2)).is_empty());
}

#[test]
fn all_day_end_is_exclusive() {
    let e = all_day("a", d(2026, 12, 7), 1);
    assert_eq!(expand(&e, d(2026, 12, 7), d(2026, 12, 7)).len(), 1);
    assert!(expand(&e, d(2026, 12, 8), d(2026, 12, 8)).is_empty());
    assert!(expand(&e, d(2026, 12, 6), d(2026, 12, 6)).is_empty());
}

#[test]
fn zero_length_event_counts_on_its_day() {
    let e = event("a", at(d(2026, 12, 10), 0, 0), 0, None);
    assert_eq!(expand(&e, d(2026, 12, 10), d(2026, 12, 10)).len(), 1);
    assert!(expand(&e, d(2026, 12, 9), d(2026, 12, 9)).is_empty());
}

#[test]
fn occurrences_of_many_events_are_sorted() {
    let events = vec![
        event("tarde", at(d(2026, 12, 7), 15, 0), 60, None),
        event("diario", at(d(2026, 12, 1), 9, 0), 30, Some(rule(Frequency::Daily, 1))),
        all_day("feriado", d(2026, 12, 8), 1),
    ];
    let found = occurrences(&events, d(2026, 12, 7), d(2026, 12, 8));
    let order: Vec<(&str, Date)> = found.iter().map(|(e, o)| (e.uid.as_str(), o.start.date)).collect();
    assert_eq!(
        order,
        vec![
            ("diario", d(2026, 12, 7)),
            ("tarde", d(2026, 12, 7)),
            ("feriado", d(2026, 12, 8)),
            ("diario", d(2026, 12, 8)),
        ]
    );
}

#[test]
fn busy_days_cover_every_day_an_event_touches() {
    let events = vec![
        all_day("viagem", d(2026, 12, 30), 3),
        event("consulta", at(d(2026, 12, 5), 10, 0), 60, None),
        event("lembrete", at(d(2026, 12, 10), 8, 0), 0, None),
        event("madrugada", at(d(2026, 12, 19), 23, 0), 120, None),
    ];
    assert_eq!(
        busy_days(&events, d(2026, 12, 1), d(2026, 12, 31)),
        vec![d(2026, 12, 5), d(2026, 12, 10), d(2026, 12, 19), d(2026, 12, 20), d(2026, 12, 30), d(2026, 12, 31)]
    );
}

#[test]
fn old_daily_series_still_reaches_today() {
    let e = event("a", at(d(1990, 1, 1), 7, 0), 15, Some(rule(Frequency::Daily, 1)));
    assert_eq!(start_dates(&expand(&e, d(2026, 12, 7), d(2026, 12, 7))), vec![d(2026, 12, 7)]);
}
