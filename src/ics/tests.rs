use super::*;
use crate::date::{Date, DateTime, Utc};
use crate::event::{Event, Frequency, Recurrence};

fn d(year: i32, month: u32, day: u32) -> Date {
    Date::new(year, month, day).expect("data válida no teste")
}

fn at(date: Date, hour: u32, minute: u32) -> DateTime {
    DateTime::new(date, hour, minute)
}

fn rule(frequency: Frequency) -> Recurrence {
    Recurrence { frequency, interval: 1, count: None, until: None }
}

// ---------------------------------------------------------------------------
// Dobra de linha

#[test]
fn unfold_joins_continuation_lines() {
    let text = "SUMMARY:Reuni\r\n ão\r\nDESCRIPTION:a\n\tb\r\n\r\nUID:1\r\n";
    assert_eq!(unfold(text), vec!["SUMMARY:Reunião", "DESCRIPTION:ab", "UID:1"]);
}

#[test]
fn fold_keeps_physical_lines_within_75_octets() {
    let long = "a".repeat(200);
    let folded = fold(&long);
    let parts: Vec<&str> = folded.split("\r\n").collect();
    assert_eq!(parts.len(), 3);
    assert_eq!(parts[0].len(), 75);
    assert_eq!(parts[1], format!(" {}", "a".repeat(74)));
    assert_eq!(parts[2], format!(" {}", "a".repeat(51)));
    assert_eq!(unfold(&folded), vec![long]);
}

#[test]
fn fold_never_splits_a_utf8_character() {
    let long = format!("DESCRIPTION:{}", "ã".repeat(60));
    let folded = fold(&long);
    for physical in folded.split("\r\n") {
        assert!(physical.len() <= 75, "linha com {} octetos", physical.len());
    }
    assert_eq!(unfold(&folded), vec![long]);
}

#[test]
fn short_lines_are_not_folded() {
    assert_eq!(fold("UID:1"), "UID:1");
    assert_eq!(fold(&"b".repeat(75)), "b".repeat(75));
}

// ---------------------------------------------------------------------------
// Escape de TEXT

#[test]
fn escapes_text_values() {
    assert_eq!(escape_text("a,b;c\\d\ne"), "a\\,b\\;c\\\\d\\ne");
    assert_eq!(escape_text("linha\r\nnova"), "linha\\nnova");
}

#[test]
fn unescapes_text_values() {
    assert_eq!(unescape_text("a\\,b\\;c\\\\d\\ne"), "a,b;c\\d\ne");
    assert_eq!(unescape_text("Linha 1\\NLinha 2"), "Linha 1\nLinha 2");
    assert_eq!(unescape_text("fim\\"), "fim\\");
    let original = "Pauta: 1) orçamento; 2) prazos, metas\\ok\nfim";
    assert_eq!(unescape_text(&escape_text(original)), original);
}

// ---------------------------------------------------------------------------
// Duração (TRIGGER e DURATION)

#[test]
fn parses_durations_in_minutes() {
    assert_eq!(parse_duration("-PT15M"), Some(-15));
    assert_eq!(parse_duration("-PT1H"), Some(-60));
    assert_eq!(parse_duration("-P1D"), Some(-1440));
    assert_eq!(parse_duration("-P1W"), Some(-10080));
    assert_eq!(parse_duration("PT0S"), Some(0));
    assert_eq!(parse_duration("+PT5M"), Some(5));
    assert_eq!(parse_duration("P1DT2H30M"), Some(1590));
    assert_eq!(parse_duration("-PT1H30M"), Some(-90));
    assert_eq!(parse_duration("PT90S"), Some(1));
    assert_eq!(parse_duration("PT1H"), Some(60));
    assert_eq!(parse_duration("P1H"), None);
    assert_eq!(parse_duration("-PT15"), None);
    assert_eq!(parse_duration("15M"), None);
    assert_eq!(parse_duration("PT99999999999999999999M"), None);
}

#[test]
fn formats_durations() {
    assert_eq!(format_duration(-15), "-PT15M");
    assert_eq!(format_duration(-60), "-PT1H");
    assert_eq!(format_duration(-1440), "-P1D");
    assert_eq!(format_duration(-1500), "-P1DT1H");
    assert_eq!(format_duration(90), "PT1H30M");
    assert_eq!(format_duration(0), "PT0S");
    for minutes in [-10080, -1441, -61, -5, 0, 1, 59, 60, 1439, 1440, 4000] {
        assert_eq!(parse_duration(&format_duration(minutes)), Some(minutes));
    }
}

// ---------------------------------------------------------------------------
// RRULE

#[test]
fn parses_simple_rrules() {
    assert_eq!(parse_rrule("FREQ=DAILY"), Some(rule(Frequency::Daily)));
    assert_eq!(
        parse_rrule("FREQ=WEEKLY;INTERVAL=2;COUNT=10"),
        Some(Recurrence { frequency: Frequency::Weekly, interval: 2, count: Some(10), until: None })
    );
    assert_eq!(
        parse_rrule("FREQ=MONTHLY;UNTIL=20270630T235959Z"),
        Some(Recurrence { frequency: Frequency::Monthly, interval: 1, count: None, until: Some(d(2027, 6, 30)) })
    );
    assert_eq!(
        parse_rrule("freq=yearly;interval=0;BYMONTH=12"),
        Some(rule(Frequency::Yearly))
    );
    assert_eq!(parse_rrule("FREQ=HOURLY"), None);
    assert_eq!(parse_rrule("INTERVAL=2"), None);
}

#[test]
fn formats_rrules() {
    assert_eq!(format_rrule(&rule(Frequency::Daily), false), "FREQ=DAILY");
    let full = Recurrence { frequency: Frequency::Weekly, interval: 2, count: Some(5), until: Some(d(2027, 1, 31)) };
    assert_eq!(format_rrule(&full, false), "FREQ=WEEKLY;INTERVAL=2;COUNT=5;UNTIL=20270131T235959");
    assert_eq!(format_rrule(&full, true), "FREQ=WEEKLY;INTERVAL=2;COUNT=5;UNTIL=20270131");
}

// ---------------------------------------------------------------------------
// Calendário inteiro

// Cada linha do código começa por um nome de propriedade: a continuação
// " os" fica na mesma linha do código, depois de \r\n, para não ser comida
// pelo `\` de fim de linha do Rust.
const SAMPLE: &str = "BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
PRODID:-//Teste//PT\r\n\
BEGIN:VTIMEZONE\r\n\
TZID:America/Campo_Grande\r\n\
BEGIN:STANDARD\r\n\
DTSTART:19700101T000000\r\n\
TZOFFSETFROM:-0400\r\n\
TZOFFSETTO:-0400\r\n\
END:STANDARD\r\n\
END:VTIMEZONE\r\n\
BEGIN:VEVENT\r\n\
UID:reuniao-1@teste\r\n\
DTSTAMP:20261201T120000Z\r\n\
DTSTART;TZID=America/Campo_Grande:20261207T140000\r\n\
DTEND;TZID=America/Campo_Grande:20261207T153000\r\n\
SUMMARY:Reunião de equipe\\, semanal\r\n\
LOCATION:Sala 3\\; bloco B\r\n\
DESCRIPTION:Pauta:\\n1. orçamento\\n2. próximos pass\r\n os\r\n\
CATEGORIES:Trabalho\r\n\
RRULE:FREQ=WEEKLY;INTERVAL=2;COUNT=10\r\n\
BEGIN:VALARM\r\n\
ACTION:DISPLAY\r\n\
DESCRIPTION:Lembrete\r\n\
TRIGGER:-PT15M\r\n\
END:VALARM\r\n\
BEGIN:VALARM\r\n\
ACTION:DISPLAY\r\n\
TRIGGER:-P1D\r\n\
END:VALARM\r\n\
END:VEVENT\r\n\
BEGIN:VEVENT\r\n\
UID:natal@teste\r\n\
DTSTART;VALUE=DATE:20261225\r\n\
DTEND;VALUE=DATE:20261226\r\n\
SUMMARY:Natal\r\n\
RRULE:FREQ=YEARLY\r\n\
END:VEVENT\r\n\
BEGIN:VEVENT\r\n\
DTSTART:20261208T120000Z\r\n\
DURATION:PT45M\r\n\
SUMMARY:Almoço\r\n\
BEGIN:VALARM\r\n\
ACTION:DISPLAY\r\n\
TRIGGER;VALUE=DATE-TIME:20261208T110000Z\r\n\
END:VALARM\r\n\
END:VEVENT\r\n\
BEGIN:VEVENT\r\n\
UID:sem-data@teste\r\n\
SUMMARY:Sem data\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";

#[test]
fn parses_a_calendar() {
    let events = parse_calendar(SAMPLE, &Utc);
    assert_eq!(events.len(), 3, "o VEVENT sem DTSTART é descartado");

    assert_eq!(
        events[0],
        Event {
            uid: "reuniao-1@teste".into(),
            summary: "Reunião de equipe, semanal".into(),
            location: "Sala 3; bloco B".into(),
            description: "Pauta:\n1. orçamento\n2. próximos passos".into(),
            start: at(d(2026, 12, 7), 14, 0),
            end: at(d(2026, 12, 7), 15, 30),
            all_day: false,
            recurrence: Some(Recurrence { frequency: Frequency::Weekly, interval: 2, count: Some(10), until: None }),
            reminder: Some(15),
            extra: vec!["CATEGORIES:Trabalho".into()],
        }
    );

    assert_eq!(
        events[1],
        Event {
            uid: "natal@teste".into(),
            summary: "Natal".into(),
            location: String::new(),
            description: String::new(),
            start: at(d(2026, 12, 25), 0, 0),
            end: at(d(2026, 12, 26), 0, 0),
            all_day: true,
            recurrence: Some(rule(Frequency::Yearly)),
            reminder: None,
            extra: Vec::new(),
        }
    );

    let lunch = &events[2];
    assert_eq!(lunch.uid, "mosaic-import-2");
    assert_eq!(lunch.summary, "Almoço");
    assert_eq!(lunch.start, at(d(2026, 12, 8), 12, 0));
    assert_eq!(lunch.end, at(d(2026, 12, 8), 12, 45));
    assert_eq!(lunch.reminder, None, "TRIGGER absoluto não vira lembrete relativo");
}

#[test]
fn missing_end_defaults_by_kind() {
    let text = "BEGIN:VCALENDAR\r\n\
BEGIN:VEVENT\r\n\
UID:a\r\n\
DTSTART;VALUE=DATE:20261231\r\n\
END:VEVENT\r\n\
BEGIN:VEVENT\r\n\
UID:b\r\n\
DTSTART:20261231T100000\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";
    let events = parse_calendar(text, &Utc);
    assert_eq!(events[0].end, at(d(2027, 1, 1), 0, 0));
    assert!(events[0].all_day);
    assert_eq!(events[1].end, events[1].start);
}

#[test]
fn serializes_one_event_exactly() {
    let event = Event {
        uid: "abc@mosaic".into(),
        summary: "Dentista".into(),
        location: "Rua A, 10".into(),
        description: String::new(),
        start: at(d(2026, 12, 9), 9, 30),
        end: at(d(2026, 12, 9), 10, 0),
        all_day: false,
        recurrence: Some(rule(Frequency::Monthly)),
        reminder: Some(60),
        extra: Vec::new(),
    };
    let text = serialize_calendar(&[event], at(d(2026, 12, 7), 12, 0));
    assert_eq!(
        text,
        "BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
PRODID:-//Mosaic//Calendar//PT-BR\r\n\
CALSCALE:GREGORIAN\r\n\
BEGIN:VEVENT\r\n\
UID:abc@mosaic\r\n\
DTSTAMP:20261207T120000Z\r\n\
DTSTART:20261209T093000\r\n\
DTEND:20261209T100000\r\n\
SUMMARY:Dentista\r\n\
LOCATION:Rua A\\, 10\r\n\
RRULE:FREQ=MONTHLY\r\n\
BEGIN:VALARM\r\n\
ACTION:DISPLAY\r\n\
DESCRIPTION:Dentista\r\n\
TRIGGER:-PT1H\r\n\
END:VALARM\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n"
    );
}

#[test]
fn serialize_then_parse_gives_the_same_events() {
    let events = vec![
        Event {
            uid: "1@mosaic".into(),
            summary: "Planejamento; trimestre, metas".into(),
            location: "Escritório\\Centro".into(),
            description: format!("Primeira linha\nSegunda linha com acentuação: {}", "ção ".repeat(40)),
            start: at(d(2026, 12, 7), 8, 0),
            end: at(d(2026, 12, 7), 9, 30),
            all_day: false,
            recurrence: Some(Recurrence { frequency: Frequency::Weekly, interval: 2, count: None, until: Some(d(2027, 3, 1)) }),
            reminder: Some(0),
            extra: vec!["CATEGORIES:Trabalho".into(), "X-MOSAIC-COR:#0050ef".into()],
        },
        Event {
            uid: "2@mosaic".into(),
            summary: "Férias".into(),
            location: String::new(),
            description: String::new(),
            start: at(d(2027, 1, 10), 0, 0),
            end: at(d(2027, 1, 20), 0, 0),
            all_day: true,
            recurrence: Some(Recurrence { frequency: Frequency::Yearly, interval: 1, count: Some(3), until: None }),
            reminder: Some(1440),
            extra: Vec::new(),
        },
        Event {
            uid: "3@mosaic".into(),
            summary: String::new(),
            location: String::new(),
            description: String::new(),
            start: at(d(2026, 12, 31), 23, 0),
            end: at(d(2027, 1, 1), 1, 0),
            all_day: false,
            recurrence: None,
            reminder: None,
            extra: Vec::new(),
        },
    ];
    let text = serialize_calendar(&events, at(d(2026, 12, 7), 12, 0));
    for physical in text.split("\r\n") {
        assert!(physical.len() <= 75);
    }
    assert_eq!(parse_calendar(&text, &Utc), events);
}
