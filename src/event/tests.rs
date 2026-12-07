use super::*;

fn at(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> DateTime {
    DateTime::new(Date::new(year, month, day).expect("data válida no teste"), hour, minute)
}

fn event(start: DateTime, end: DateTime) -> Event {
    Event {
        uid: "e".into(),
        summary: String::new(),
        location: String::new(),
        description: String::new(),
        start,
        end,
        all_day: false,
        recurrence: None,
        reminder: None,
        extra: Vec::new(),
    }
}

#[test]
fn frequency_names_in_ics_and_in_the_editor() {
    let all = [Frequency::Daily, Frequency::Weekly, Frequency::Monthly, Frequency::Yearly];
    for f in all {
        assert_eq!(Frequency::from_ics(f.as_ics()), Some(f));
        assert_eq!(Frequency::from_key(f.key()), Some(f));
    }
    assert_eq!(Frequency::from_ics("weekly"), Some(Frequency::Weekly));
    assert_eq!(Frequency::as_ics(Frequency::Monthly), "MONTHLY");
    assert_eq!(Frequency::key(Frequency::Yearly), "yearly");
    assert_eq!(Frequency::from_ics("HOURLY"), None);
    assert_eq!(Frequency::from_key(""), None);
}

#[test]
fn duration_in_minutes_never_negative() {
    assert_eq!(event(at(2026, 12, 7, 23, 30), at(2026, 12, 8, 0, 15)).duration_minutes(), 45);
    assert_eq!(event(at(2026, 12, 7, 10, 0), at(2026, 12, 7, 10, 0)).duration_minutes(), 0);
    assert_eq!(event(at(2026, 12, 7, 10, 0), at(2026, 12, 7, 9, 0)).duration_minutes(), 0);
}
