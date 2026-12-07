//! iCalendar (RFC 5545) feito à mão, só o que o app usa: VEVENT com UID,
//! DTSTART, DTEND/DURATION, SUMMARY, LOCATION, DESCRIPTION, RRULE simples e o
//! primeiro VALARM com TRIGGER relativo ao início.
//!
//! Horas com "Z" (UTC) são trazidas para a hora local pela `Zone`; horas com
//! TZID são lidas como hora local (o app grava hora flutuante, sem fuso).
//! Outros componentes (VTODO, VTIMEZONE) são ignorados e não são regravados.

use crate::date::{Date, DateTime, Utc, Zone};
use crate::event::{Event, Frequency, Recurrence};

/// Limite de octetos por linha física (sem o CRLF).
const LINE_OCTETS: usize = 75;
const PRODID: &str = "-//Mosaic//Calendar//PT-BR";

// ---------------------------------------------------------------------------
// Linhas

/// Junta as linhas dobradas: uma linha que começa com espaço ou tab continua
/// a anterior (sem esse primeiro caractere). Aceita CRLF ou só LF.
pub fn unfold(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for raw in text.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        match (line.strip_prefix([' ', '\t']), line.is_empty()) {
            (Some(rest), _) if !lines.is_empty() => {
                if let Some(last) = lines.last_mut() {
                    last.push_str(rest);
                }
            }
            (_, true) => {}
            _ => lines.push(line.to_string()),
        }
    }
    lines
}

/// Dobra uma linha lógica em linhas físicas de até 75 octetos, sem partir
/// um caractere UTF-8 ao meio. As continuações começam com um espaço.
pub fn fold(line: &str) -> String {
    let mut out = String::with_capacity(line.len() + line.len() / LINE_OCTETS * 3);
    let mut width = 0;
    for ch in line.chars() {
        let len = ch.len_utf8();
        if width + len > LINE_OCTETS {
            out.push_str("\r\n ");
            width = 1;
        }
        out.push(ch);
        width += len;
    }
    out
}

/// Escape de valores TEXT: barra, ponto e vírgula, vírgula e quebra de linha.
pub fn escape_text(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            ';' => out.push_str("\\;"),
            ',' => out.push_str("\\,"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            _ => out.push(ch),
        }
    }
    out
}

pub fn unescape_text(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('n' | 'N') => out.push('\n'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

/// Uma linha de conteúdo: NOME;PARAM=valor;...:valor
struct ContentLine<'a> {
    name: String,
    params: Vec<(String, String)>,
    value: &'a str,
    raw: &'a str,
}

impl ContentLine<'_> {
    fn param(&self, key: &str) -> Option<&str> {
        self.params.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }

    fn has_param(&self, key: &str, expected: &str) -> bool {
        self.param(key).is_some_and(|v| v.eq_ignore_ascii_case(expected))
    }
}

/// Divide `text` em `separator`, menos dentro de aspas (valores de parâmetro).
fn split_unquoted(text: &str, separator: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut quoted = false;
    let mut start = 0;
    for (i, ch) in text.char_indices() {
        match ch {
            '"' => quoted = !quoted,
            c if c == separator && !quoted => {
                parts.push(&text[start..i]);
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    parts.push(&text[start..]);
    parts
}

fn parse_content_line(line: &str) -> Option<ContentLine<'_>> {
    let head_len = split_unquoted(line, ':').first().map(|h| h.len())?;
    let value = line.get(head_len + 1..)?;
    let mut head = split_unquoted(&line[..head_len], ';').into_iter();
    let name = head.next()?.trim().to_ascii_uppercase();
    let params = head
        .filter_map(|p| p.split_once('='))
        .map(|(k, v)| (k.trim().to_ascii_uppercase(), v.trim_matches('"').to_string()))
        .collect();
    Some(ContentLine { name, params, value, raw: line })
}

// ---------------------------------------------------------------------------
// Valores

/// Duração do iCalendar ("-PT15M", "P1DT2H", "-P1W") em minutos (segundos
/// arredondados para baixo). `None` se malformada.
pub fn parse_duration(value: &str) -> Option<i64> {
    let value = value.trim();
    let (sign, rest) = match value.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, value.strip_prefix('+').unwrap_or(value)),
    };
    let body = rest.strip_prefix(['P', 'p'])?;
    let mut seconds: i64 = 0;
    let mut number: Option<i64> = None;
    let mut in_time = false;
    for ch in body.chars() {
        let unit = match (ch.to_ascii_uppercase(), in_time) {
            (c, _) if c.is_ascii_digit() => {
                let digit = i64::from(c.to_digit(10)?);
                number = Some(number.unwrap_or(0).checked_mul(10)?.checked_add(digit)?);
                continue;
            }
            ('T', false) => {
                in_time = true;
                continue;
            }
            ('W', false) => 604_800,
            ('D', false) => 86_400,
            ('H', true) => 3_600,
            ('M', true) => 60,
            ('S', true) => 1,
            _ => return None,
        };
        seconds = seconds.checked_add(number.take()?.checked_mul(unit)?)?;
    }
    number.is_none().then_some(sign * seconds.div_euclid(60))
}

/// Minutos como duração do iCalendar ("-PT15M", "-P1D", "PT0S").
pub fn format_duration(minutes: i64) -> String {
    let sign = if minutes < 0 { "-" } else { "" };
    let total = minutes.unsigned_abs();
    let (days, hours, mins) = (total / 1440, total % 1440 / 60, total % 60);
    let date_part = if days > 0 { format!("{days}D") } else { String::new() };
    let time_part: String = [(hours, 'H'), (mins, 'M')]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, unit)| format!("{n}{unit}"))
        .collect();
    match (date_part.is_empty(), time_part.is_empty()) {
        (true, true) => "PT0S".to_string(),
        (false, true) => format!("{sign}P{date_part}"),
        _ => format!("{sign}P{date_part}T{time_part}"),
    }
}

/// RRULE simples: FREQ, INTERVAL, COUNT e UNTIL. O resto é ignorado. O UNTIL
/// fica só com a data (em UTC, se vier com "Z": pode adiantar um dia).
pub fn parse_rrule(value: &str) -> Option<Recurrence> {
    let mut frequency = None;
    let mut rule = Recurrence { frequency: Frequency::Daily, interval: 1, count: None, until: None };
    for part in value.split(';') {
        let Some((key, value)) = part.split_once('=') else { continue };
        let value = value.trim();
        match key.trim().to_ascii_uppercase().as_str() {
            "FREQ" => frequency = Frequency::from_ics(value),
            "INTERVAL" => rule.interval = value.parse().ok().filter(|n| *n > 0).unwrap_or(1),
            "COUNT" => rule.count = value.parse().ok(),
            "UNTIL" => rule.until = value.get(..8).and_then(Date::parse_compact),
            _ => {}
        }
    }
    frequency.map(|frequency| Recurrence { frequency, ..rule })
}

/// O UNTIL tem o mesmo tipo do DTSTART: data no dia inteiro, hora flutuante
/// (fim do dia) no resto.
pub fn format_rrule(rule: &Recurrence, all_day: bool) -> String {
    let time = if all_day { "" } else { "T235959" };
    let mut parts = vec![format!("FREQ={}", rule.frequency.as_ics())];
    parts.extend((rule.interval > 1).then(|| format!("INTERVAL={}", rule.interval)));
    parts.extend(rule.count.map(|n| format!("COUNT={n}")));
    parts.extend(rule.until.map(|d| format!("UNTIL={}{time}", d.to_compact())));
    parts.join(";")
}

/// DTSTART/DTEND: (hora local, é dia inteiro?)
fn parse_when(line: &ContentLine, zone: &dyn Zone) -> Option<(DateTime, bool)> {
    let value = line.value.trim();
    if line.has_param("VALUE", "DATE") || value.len() == 8 {
        return Date::parse_compact(value).map(|d| (DateTime::at_midnight(d), true));
    }
    match value.strip_suffix(['Z', 'z']) {
        Some(utc) => DateTime::parse_compact(utc).map(|t| (zone.from_unix(Utc.to_unix(t)), false)),
        None => DateTime::parse_compact(value).map(|t| (t, false)),
    }
}

/// TRIGGER relativo ao início -> minutos antes. Gatilhos absolutos ou
/// relativos ao fim não viram lembrete.
fn parse_trigger(line: &ContentLine) -> Option<i64> {
    let relative_to_start = !line.has_param("VALUE", "DATE-TIME") && !line.has_param("RELATED", "END");
    relative_to_start.then(|| parse_duration(line.value)).flatten().map(|m| -m)
}

// ---------------------------------------------------------------------------
// Leitura

#[derive(Default)]
struct Draft {
    uid: Option<String>,
    summary: String,
    location: String,
    description: String,
    start: Option<(DateTime, bool)>,
    end: Option<DateTime>,
    duration: Option<i64>,
    recurrence: Option<Recurrence>,
    reminder: Option<i64>,
    extra: Vec<String>,
}

impl Draft {
    fn apply(&mut self, line: &ContentLine, in_alarm: bool, zone: &dyn Zone) {
        match (in_alarm, line.name.as_str()) {
            (true, "TRIGGER") => self.reminder = self.reminder.or_else(|| parse_trigger(line)),
            (true, _) => {}
            (false, "UID") => self.uid = Some(line.value.trim().to_string()),
            (false, "SUMMARY") => self.summary = unescape_text(line.value),
            (false, "LOCATION") => self.location = unescape_text(line.value),
            (false, "DESCRIPTION") => self.description = unescape_text(line.value),
            (false, "DTSTART") => self.start = parse_when(line, zone),
            (false, "DTEND") => self.end = parse_when(line, zone).map(|(t, _)| t),
            (false, "DURATION") => self.duration = parse_duration(line.value),
            (false, "RRULE") => self.recurrence = parse_rrule(line.value),
            // Regravado a cada gravação.
            (false, "DTSTAMP") => {}
            (false, _) => self.extra.push(line.raw.to_string()),
        }
    }

    /// Sem DTSTART o VEVENT não é aproveitado. Sem fim: DURATION, senão um
    /// dia (dia inteiro) ou duração zero.
    fn build(self, index: usize) -> Option<Event> {
        let (start, all_day) = self.start?;
        let fallback = if all_day { 1440 } else { 0 };
        let end = self
            .end
            .or_else(|| self.duration.map(|m| start.add_minutes(m)))
            .unwrap_or_else(|| start.add_minutes(fallback))
            .max(start);
        Some(Event {
            uid: self.uid.filter(|u| !u.is_empty()).unwrap_or_else(|| format!("mosaic-import-{index}")),
            summary: self.summary,
            location: self.location,
            description: self.description,
            start,
            end,
            all_day,
            recurrence: self.recurrence,
            reminder: self.reminder,
            extra: self.extra,
        })
    }
}

pub fn parse_calendar(text: &str, zone: &dyn Zone) -> Vec<Event> {
    let mut events = Vec::new();
    let mut draft: Option<Draft> = None;
    let mut in_alarm = false;
    for line in unfold(text) {
        let Some(content) = parse_content_line(&line) else { continue };
        let marker = content.value.trim().to_ascii_uppercase();
        match (content.name.as_str(), marker.as_str()) {
            ("BEGIN", "VEVENT") => {
                draft = Some(Draft::default());
                in_alarm = false;
            }
            ("END", "VEVENT") => {
                let index = events.len();
                events.extend(draft.take().and_then(|d| d.build(index)));
            }
            ("BEGIN", "VALARM") => in_alarm = true,
            ("END", "VALARM") => in_alarm = false,
            _ => {
                if let Some(d) = draft.as_mut() {
                    d.apply(&content, in_alarm, zone);
                }
            }
        }
    }
    events
}

// ---------------------------------------------------------------------------
// Escrita

fn format_when(name: &str, when: DateTime, all_day: bool) -> String {
    match all_day {
        true => format!("{name};VALUE=DATE:{}", when.date.to_compact()),
        false => format!("{name}:{}", when.to_compact()),
    }
}

fn optional_text(name: &str, value: &str) -> Option<String> {
    (!value.is_empty()).then(|| format!("{name}:{}", escape_text(value)))
}

fn alarm_lines(summary: &str, minutes_before: i64) -> Vec<String> {
    vec![
        "BEGIN:VALARM".to_string(),
        "ACTION:DISPLAY".to_string(),
        format!("DESCRIPTION:{}", escape_text(summary)),
        format!("TRIGGER:{}", format_duration(-minutes_before)),
        "END:VALARM".to_string(),
    ]
}

fn event_lines(event: &Event, stamp_utc: DateTime) -> Vec<String> {
    let mut lines = vec![
        "BEGIN:VEVENT".to_string(),
        format!("UID:{}", event.uid),
        format!("DTSTAMP:{}Z", stamp_utc.to_compact()),
        format_when("DTSTART", event.start, event.all_day),
        format_when("DTEND", event.end, event.all_day),
        format!("SUMMARY:{}", escape_text(&event.summary)),
    ];
    lines.extend(optional_text("LOCATION", &event.location));
    lines.extend(optional_text("DESCRIPTION", &event.description));
    lines.extend(event.recurrence.as_ref().map(|r| format!("RRULE:{}", format_rrule(r, event.all_day))));
    lines.extend(event.extra.iter().cloned());
    lines.extend(event.reminder.map(|m| alarm_lines(&event.summary, m)).unwrap_or_default());
    lines.push("END:VEVENT".to_string());
    lines
}

/// O arquivo inteiro, com CRLF e linhas dobradas. `stamp_utc` vai no DTSTAMP.
pub fn serialize_calendar(events: &[Event], stamp_utc: DateTime) -> String {
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_string(),
        "VERSION:2.0".to_string(),
        format!("PRODID:{PRODID}"),
        "CALSCALE:GREGORIAN".to_string(),
    ];
    lines.extend(events.iter().flat_map(|e| event_lines(e, stamp_utc)));
    lines.push("END:VCALENDAR".to_string());
    let mut text = lines.iter().map(|l| fold(l)).collect::<Vec<_>>().join("\r\n");
    text.push_str("\r\n");
    text
}

#[cfg(test)]
mod tests;
