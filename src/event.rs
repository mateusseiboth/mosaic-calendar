//! O compromisso como o app o guarda: um VEVENT do iCalendar reduzido ao
//! que as telas usam, mais as linhas que o app não entende (regravadas como
//! vieram, para não perder dados de quem importou o arquivo de outro lugar).

use crate::date::{Date, DateTime};

/// Frequência de um RRULE simples. As regras BYDAY/BYMONTH etc. não são
/// interpretadas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frequency {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

/// (frequência, nome no iCalendar, chave usada pelas telas)
const FREQUENCIES: [(Frequency, &str, &str); 4] = [
    (Frequency::Daily, "DAILY", "daily"),
    (Frequency::Weekly, "WEEKLY", "weekly"),
    (Frequency::Monthly, "MONTHLY", "monthly"),
    (Frequency::Yearly, "YEARLY", "yearly"),
];

impl Frequency {
    fn entry(self) -> (Frequency, &'static str, &'static str) {
        FREQUENCIES.into_iter().find(|(f, _, _)| *f == self).unwrap_or(FREQUENCIES[0])
    }

    /// "WEEKLY" (sem diferenciar maiúsculas).
    pub fn from_ics(value: &str) -> Option<Frequency> {
        FREQUENCIES.into_iter().find(|(_, ics, _)| ics.eq_ignore_ascii_case(value)).map(|(f, _, _)| f)
    }

    pub fn as_ics(self) -> &'static str {
        self.entry().1
    }

    /// "weekly", como o editor manda.
    pub fn from_key(key: &str) -> Option<Frequency> {
        FREQUENCIES.into_iter().find(|(_, _, k)| *k == key).map(|(f, _, _)| f)
    }

    pub fn key(self) -> &'static str {
        self.entry().2
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recurrence {
    pub frequency: Frequency,
    /// A cada quantos períodos (1 = todo período).
    pub interval: u32,
    /// Total de ocorrências, contando a primeira.
    pub count: Option<u32>,
    /// Último dia possível (inclusive).
    pub until: Option<Date>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub uid: String,
    pub summary: String,
    pub location: String,
    pub description: String,
    pub start: DateTime,
    /// Fim exclusivo. Dia inteiro: meia-noite do dia seguinte ao último.
    pub end: DateTime,
    pub all_day: bool,
    pub recurrence: Option<Recurrence>,
    /// Minutos antes do início em que o lembrete dispara (`None` = sem lembrete).
    pub reminder: Option<i64>,
    /// Propriedades do VEVENT que o app não usa, como vieram do arquivo.
    pub extra: Vec<String>,
}

impl Event {
    pub fn duration_minutes(&self) -> i64 {
        (self.end.to_minutes() - self.start.to_minutes()).max(0)
    }
}

#[cfg(test)]
mod tests;
