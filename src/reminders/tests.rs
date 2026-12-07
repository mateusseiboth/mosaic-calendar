use super::*;
use crate::date::{Date, DateTime, Utc, Zone};
use crate::event::{Event, Frequency, Recurrence};

fn d(year: i32, month: u32, day: u32) -> Date {
    Date::new(year, month, day).expect("data válida no teste")
}

fn at(date: Date, hour: u32, minute: u32) -> DateTime {
    DateTime::new(date, hour, minute)
}

fn unix(date: Date, hour: u32, minute: u32) -> i64 {
    Utc.to_unix(at(date, hour, minute))
}

fn meeting() -> Event {
    Event {
        uid: "r1".into(),
        summary: "Reunião".into(),
        location: "Sala 3".into(),
        description: String::new(),
        start: at(d(2026, 12, 7), 14, 0),
        end: at(d(2026, 12, 7), 15, 0),
        all_day: false,
        recurrence: None,
        reminder: Some(15),
        extra: Vec::new(),
    }
}

#[test]
fn reminds_before_the_start() {
    let now = unix(d(2026, 12, 7), 10, 0);
    assert_eq!(
        upcoming(&[meeting()], now, &Utc),
        vec![Reminder {
            id: "r1@20261207T140000".into(),
            title: "Reunião".into(),
            when: unix(d(2026, 12, 7), 13, 45),
            body: "07/12 14:00, Sala 3".into(),
        }]
    );
}

#[test]
fn skips_reminders_already_due_and_events_without_one() {
    let after = unix(d(2026, 12, 7), 13, 50);
    assert!(upcoming(&[meeting()], after, &Utc).is_empty());
    let silent = Event { reminder: None, ..meeting() };
    assert!(upcoming(&[silent], unix(d(2026, 12, 7), 10, 0), &Utc).is_empty());
}

#[test]
fn reminder_due_right_now_is_kept() {
    let now = unix(d(2026, 12, 7), 13, 45);
    assert_eq!(upcoming(&[meeting()], now, &Utc).len(), 1);
}

#[test]
fn repeating_event_gives_one_reminder_per_occurrence_in_the_horizon() {
    let daily = Event {
        uid: "d".into(),
        summary: "Remédio".into(),
        location: String::new(),
        start: at(d(2026, 12, 1), 8, 0),
        end: at(d(2026, 12, 1), 8, 0),
        recurrence: Some(Recurrence { frequency: Frequency::Daily, interval: 1, count: None, until: None }),
        reminder: Some(0),
        ..meeting()
    };
    let now = unix(d(2026, 12, 7), 9, 0);
    let list = upcoming(&[daily], now, &Utc);
    assert_eq!(list.len(), 30);
    assert_eq!(list[0].id, "d@20261208T080000");
    assert_eq!(list[0].when, unix(d(2026, 12, 8), 8, 0));
    assert_eq!(list[0].body, "08/12 08:00");
    assert_eq!(list[29].id, "d@20270106T080000");
}

#[test]
fn all_day_reminder_body() {
    let christmas = Event {
        uid: "natal".into(),
        summary: "Natal".into(),
        location: String::new(),
        start: at(d(2026, 12, 25), 0, 0),
        end: at(d(2026, 12, 26), 0, 0),
        all_day: true,
        reminder: Some(1440),
        ..meeting()
    };
    let list = upcoming(&[christmas], unix(d(2026, 12, 20), 12, 0), &Utc);
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].when, unix(d(2026, 12, 24), 0, 0));
    assert_eq!(list[0].body, "25/12, dia inteiro");
}

#[test]
fn untitled_event_gets_a_readable_title() {
    let untitled = Event { summary: String::new(), ..meeting() };
    let list = upcoming(&[untitled], unix(d(2026, 12, 7), 10, 0), &Utc);
    assert_eq!(list[0].title, "(sem assunto)");
}

#[test]
fn sorted_by_time() {
    let early = Event { uid: "cedo".into(), start: at(d(2026, 12, 7), 11, 0), end: at(d(2026, 12, 7), 12, 0), ..meeting() };
    let list = upcoming(&[meeting(), early], unix(d(2026, 12, 7), 10, 0), &Utc);
    let ids: Vec<&str> = list.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, vec!["cedo@20261207T110000", "r1@20261207T140000"]);
}

#[test]
fn json_contract_for_the_shell() {
    let list = upcoming(&[meeting()], unix(d(2026, 12, 7), 10, 0), &Utc);
    let value: serde_json::Value = serde_json::from_str(&to_json(&list)).expect("JSON válido");
    assert_eq!(value["version"], 1);
    let first = &value["reminders"][0];
    assert_eq!(first["id"], "r1@20261207T140000");
    assert_eq!(first["title"], "Reunião");
    assert_eq!(first["when"], unix(d(2026, 12, 7), 13, 45));
    assert_eq!(first["body"], "07/12 14:00, Sala 3");
    let empty: serde_json::Value = serde_json::from_str(&to_json(&[])).expect("JSON válido");
    assert_eq!(empty["reminders"].as_array().map(Vec::len), Some(0));
}
