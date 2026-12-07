use super::*;
use crate::date::{Date, DateTime};
use crate::event::{Event, Frequency, Recurrence};

fn d(year: i32, month: u32, day: u32) -> Date {
    Date::new(year, month, day).expect("data válida no teste")
}

fn at(date: Date, hour: u32, minute: u32) -> DateTime {
    DateTime::new(date, hour, minute)
}

fn saved() -> Event {
    Event {
        uid: "abc@mosaic".into(),
        summary: "Aula de inglês".into(),
        location: "Escola".into(),
        description: "Levar o livro".into(),
        start: at(d(2026, 12, 8), 19, 0),
        end: at(d(2026, 12, 8), 20, 30),
        all_day: false,
        recurrence: Some(Recurrence { frequency: Frequency::Weekly, interval: 2, count: Some(5), until: None }),
        reminder: Some(15),
        extra: vec!["CATEGORIES:Estudo".into()],
    }
}

fn blank() -> EventForm {
    EventForm {
        uid: String::new(),
        summary: String::new(),
        location: String::new(),
        description: String::new(),
        start: "2026-12-07T10:00".into(),
        all_day: false,
        duration: 60,
        reminder: NO_REMINDER,
        repeat: String::new(),
    }
}

fn no_uid() -> String {
    panic!("não devia gerar uid")
}

#[test]
fn event_to_form() {
    assert_eq!(
        to_form(&saved()),
        EventForm {
            uid: "abc@mosaic".into(),
            summary: "Aula de inglês".into(),
            location: "Escola".into(),
            description: "Levar o livro".into(),
            start: "2026-12-08T19:00".into(),
            all_day: false,
            duration: 90,
            reminder: 15,
            repeat: "weekly".into(),
        }
    );
}

#[test]
fn unchanged_form_gives_back_the_same_event() {
    let event = saved();
    assert_eq!(from_form(&to_form(&event), Some(&event), no_uid), Some(event));
}

#[test]
fn new_event_gets_a_fresh_uid_and_trimmed_text() {
    let form = EventForm { summary: "  Dentista ".into(), location: " Centro".into(), description: "obs\n\n".into(), ..blank() };
    let event = from_form(&form, None, || "novo@mosaic".into()).expect("formulário válido");
    assert_eq!(event.uid, "novo@mosaic");
    assert_eq!(event.summary, "Dentista");
    assert_eq!(event.location, "Centro");
    assert_eq!(event.description, "obs");
    assert_eq!(event.start, at(d(2026, 12, 7), 10, 0));
    assert_eq!(event.end, at(d(2026, 12, 7), 11, 0));
    assert_eq!(event.reminder, None);
    assert_eq!(event.recurrence, None);
    assert!(event.extra.is_empty());
}

#[test]
fn all_day_starts_at_midnight_and_lasts_whole_days() {
    let form = EventForm { start: "2026-12-25T10:00".into(), all_day: true, duration: 60, ..blank() };
    let event = from_form(&form, None, || "x".into()).expect("formulário válido");
    assert_eq!(event.start, at(d(2026, 12, 25), 0, 0));
    assert_eq!(event.end, at(d(2026, 12, 26), 0, 0));
    let long = EventForm { all_day: true, duration: 3 * 1440 - 30, ..form };
    let trip = from_form(&long, None, || "x".into()).expect("formulário válido");
    assert_eq!(trip.end, at(d(2026, 12, 28), 0, 0));
}

#[test]
fn changing_the_frequency_resets_the_rule() {
    let event = saved();
    let form = EventForm { repeat: "monthly".into(), ..to_form(&event) };
    let changed = from_form(&form, Some(&event), no_uid).expect("formulário válido");
    assert_eq!(
        changed.recurrence,
        Some(Recurrence { frequency: Frequency::Monthly, interval: 1, count: None, until: None })
    );
    let once = EventForm { repeat: String::new(), ..to_form(&event) };
    assert_eq!(from_form(&once, Some(&event), no_uid).and_then(|e| e.recurrence), None);
}

#[test]
fn negative_duration_becomes_zero() {
    let form = EventForm { duration: -30, ..blank() };
    let event = from_form(&form, None, || "x".into()).expect("formulário válido");
    assert_eq!(event.end, event.start);
}

#[test]
fn invalid_start_is_rejected() {
    let form = EventForm { start: "amanhã".into(), ..blank() };
    assert_eq!(from_form(&form, None, || "x".into()), None);
}

#[test]
fn reads_the_json_the_editor_sends() {
    let json = r#"{"summary":"Café","start":"2026-12-07T08:30","duration":30,"reminder":5,"repeat":"daily"}"#;
    let form: EventForm = serde_json::from_str(json).expect("JSON do editor");
    assert_eq!(form.uid, "");
    assert!(!form.all_day);
    let event = from_form(&form, None, || "y".into()).expect("formulário válido");
    assert_eq!(event.reminder, Some(5));
    assert_eq!(event.recurrence.map(|r| r.frequency), Some(Frequency::Daily));
    let without_reminder: EventForm = serde_json::from_str(r#"{"start":"2026-12-07T08:30"}"#).expect("JSON mínimo");
    assert_eq!(without_reminder.reminder, NO_REMINDER);
}
