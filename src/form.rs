//! O formulário que o editor (EditPage.qml) manda e recebe em JSON, e a
//! conversão para o compromisso gravado.

use serde::{Deserialize, Serialize};

use crate::date::DateTime;
use crate::event::{Event, Frequency, Recurrence};

/// `reminder` do formulário quando não há lembrete.
pub const NO_REMINDER: i64 = -1;
const MINUTES_PER_DAY: i64 = 1440;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct EventForm {
    /// Vazio num compromisso novo.
    pub uid: String,
    pub summary: String,
    pub location: String,
    pub description: String,
    /// "AAAA-MM-DDTHH:MM", hora local.
    pub start: String,
    pub all_day: bool,
    /// Minutos.
    pub duration: i64,
    /// Minutos antes do início; `NO_REMINDER` = nenhum.
    pub reminder: i64,
    /// "", "daily", "weekly", "monthly" ou "yearly".
    pub repeat: String,
}

impl Default for EventForm {
    fn default() -> Self {
        EventForm {
            uid: String::new(),
            summary: String::new(),
            location: String::new(),
            description: String::new(),
            start: String::new(),
            all_day: false,
            duration: 0,
            reminder: NO_REMINDER,
            repeat: String::new(),
        }
    }
}

pub fn to_form(event: &Event) -> EventForm {
    EventForm {
        uid: event.uid.clone(),
        summary: event.summary.clone(),
        location: event.location.clone(),
        description: event.description.clone(),
        start: event.start.to_iso(),
        all_day: event.all_day,
        duration: event.duration_minutes(),
        reminder: event.reminder.unwrap_or(NO_REMINDER),
        repeat: event.recurrence.as_ref().map_or("", |r| r.frequency.key()).to_string(),
    }
}

/// O compromisso que o formulário descreve, ou `None` se a data não for
/// válida. `previous` é a versão gravada (na edição): dela vêm as linhas que
/// o app não entende e o intervalo/contagem/fim da repetição, quando a
/// frequência não mudou.
pub fn from_form(form: &EventForm, previous: Option<&Event>, new_uid: impl FnOnce() -> String) -> Option<Event> {
    let typed = DateTime::parse_iso(&form.start)?;
    let start = if form.all_day { DateTime::at_midnight(typed.date) } else { typed };
    let duration = normalize_duration(form.duration, form.all_day);
    let uid = Some(form.uid.trim()).filter(|u| !u.is_empty()).map(str::to_string);
    Some(Event {
        uid: uid.unwrap_or_else(new_uid),
        summary: form.summary.trim().to_string(),
        location: form.location.trim().to_string(),
        description: form.description.trim_end().to_string(),
        start,
        end: start.add_minutes(duration),
        all_day: form.all_day,
        recurrence: build_recurrence(&form.repeat, previous),
        reminder: (form.reminder >= 0).then_some(form.reminder),
        extra: previous.map(|e| e.extra.clone()).unwrap_or_default(),
    })
}

/// Nunca negativa; no dia inteiro, arredondada para cima em dias (mínimo um).
fn normalize_duration(minutes: i64, all_day: bool) -> i64 {
    let minutes = minutes.max(0);
    match all_day {
        true => (minutes.max(1) + MINUTES_PER_DAY - 1) / MINUTES_PER_DAY * MINUTES_PER_DAY,
        false => minutes,
    }
}

fn build_recurrence(key: &str, previous: Option<&Event>) -> Option<Recurrence> {
    let frequency = Frequency::from_key(key)?;
    let kept = previous.and_then(|e| e.recurrence.clone()).filter(|r| r.frequency == frequency);
    Some(kept.unwrap_or(Recurrence { frequency, interval: 1, count: None, until: None }))
}

#[cfg(test)]
mod tests;
