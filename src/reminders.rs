//! Os próximos lembretes, gravados em `reminders.json` para o shell mostrar
//! como notificação (contrato no README):
//!
//! ```json
//! {"version":1,"reminders":[{"id":"uid@20261207T140000","title":"Reunião","when":1796651100,"body":"07/12 14:00, Sala 3"}]}
//! ```
//!
//! `when` é o instante Unix (segundos) em que o lembrete dispara; `id` é
//! estável por ocorrência, para o shell não mostrar o mesmo lembrete duas vezes.

use serde::Serialize;

use crate::date::{DateTime, Zone};
use crate::event::Event;
use crate::recurrence::{Occurrence, expand};

/// Quantos dias à frente o arquivo cobre. O app reescreve o arquivo ao abrir,
/// a cada alteração e de tempos em tempos enquanto está aberto.
pub const HORIZON_DAYS: i64 = 30;
/// Teto de entradas, para o arquivo não crescer com séries diárias.
pub const MAX_REMINDERS: usize = 200;
pub const UNTITLED: &str = "(sem assunto)";
const FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reminder {
    pub id: String,
    pub title: String,
    pub when: i64,
    pub body: String,
}

#[derive(Serialize)]
struct ReminderFile<'a> {
    version: u32,
    reminders: &'a [Reminder],
}

/// Lembretes que disparam de `now` (inclusive) até `now + HORIZON_DAYS`, em ordem.
pub fn upcoming(events: &[Event], now: i64, zone: &dyn Zone) -> Vec<Reminder> {
    let until = now + HORIZON_DAYS * 86_400;
    let mut list: Vec<Reminder> = events.iter().flat_map(|e| event_reminders(e, now, until, zone)).collect();
    list.sort_by(|a, b| a.when.cmp(&b.when).then_with(|| a.id.cmp(&b.id)));
    list.truncate(MAX_REMINDERS);
    list
}

pub fn to_json(reminders: &[Reminder]) -> String {
    let file = ReminderFile { version: FORMAT_VERSION, reminders };
    serde_json::to_string_pretty(&file).unwrap_or_else(|_| "{\"version\":1,\"reminders\":[]}".to_string())
}

fn event_reminders(event: &Event, now: i64, until: i64, zone: &dyn Zone) -> Vec<Reminder> {
    let Some(minutes) = event.reminder else { return Vec::new() };
    // Folga em dias para pegar ocorrências cujo lembrete cai dentro da janela.
    let lead_days = minutes.abs() / 1440 + 2;
    let from = zone.from_unix(now).date.add_days(-lead_days);
    let to = zone.from_unix(until).date.add_days(lead_days);
    expand(event, from, to)
        .into_iter()
        .map(|o| (zone.to_unix(o.start) - minutes * 60, o))
        .filter(|(when, _)| (now..=until).contains(when))
        .map(|(when, o)| build_reminder(event, &o, when))
        .collect()
}

fn build_reminder(event: &Event, occurrence: &Occurrence, when: i64) -> Reminder {
    let title = match event.summary.trim() {
        "" => UNTITLED.to_string(),
        summary => summary.to_string(),
    };
    Reminder {
        id: format!("{}@{}", event.uid, occurrence.start.to_compact()),
        title,
        when,
        body: build_body(event, occurrence.start),
    }
}

/// "07/12 14:00, Sala 3" ou "25/12, dia inteiro".
fn build_body(event: &Event, start: DateTime) -> String {
    let day = format!("{:02}/{:02}", start.date.day, start.date.month);
    let when = match event.all_day {
        true => format!("{day}, dia inteiro"),
        false => format!("{day} {:02}:{:02}", start.hour, start.minute),
    };
    match event.location.trim() {
        "" => when,
        place => format!("{when}, {place}"),
    }
}

#[cfg(test)]
mod tests;
