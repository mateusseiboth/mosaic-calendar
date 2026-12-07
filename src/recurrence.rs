//! Expansão de RRULE simples (DAILY, WEEKLY, MONTHLY, YEARLY com INTERVAL,
//! COUNT e UNTIL) num intervalo de dias.
//!
//! Como manda a RFC 5545, datas que não existem (31 de abril, 29 de
//! fevereiro fora de ano bissexto) são puladas e não contam no COUNT.

use std::collections::BTreeSet;

use crate::date::{Date, DateTime};
use crate::event::{Event, Frequency, Recurrence};

/// Teto de passos por série, contra arquivos malformados (100 anos por dia
/// cabem com folga).
const MAX_STEPS: u32 = 100_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Occurrence {
    pub start: DateTime,
    pub end: DateTime,
}

/// As ocorrências do compromisso que tocam os dias `from` a `to` (inclusive).
pub fn expand(event: &Event, from: Date, to: Date) -> Vec<Occurrence> {
    let range_start = DateTime::at_midnight(from);
    let range_end = DateTime::at_midnight(to.add_days(1));
    let duration = event.duration_minutes();
    starts(event, to)
        .into_iter()
        .map(|start| Occurrence { start, end: start.add_minutes(duration) })
        .filter(|o| overlaps(o, range_start, range_end))
        .collect()
}

/// Ocorrências de vários compromissos, em ordem de início (e de uid no empate).
pub fn occurrences(events: &[Event], from: Date, to: Date) -> Vec<(&Event, Occurrence)> {
    let mut found: Vec<(&Event, Occurrence)> = events
        .iter()
        .flat_map(|e| expand(e, from, to).into_iter().map(move |o| (e, o)))
        .collect();
    found.sort_by(|(a, x), (b, y)| x.start.cmp(&y.start).then_with(|| a.uid.cmp(&b.uid)));
    found
}

/// Os dias entre `from` e `to` em que há algum compromisso, em ordem.
pub fn busy_days(events: &[Event], from: Date, to: Date) -> Vec<Date> {
    let mut days = BTreeSet::new();
    for (_, o) in occurrences(events, from, to) {
        let last_moment = o.end.add_minutes(-1).max(o.start);
        let first = o.start.date.max(from).to_days();
        let last = last_moment.date.min(to).to_days();
        days.extend((first..=last).map(Date::from_days));
    }
    days.into_iter().collect()
}

/// Um intervalo [start, end) toca [range_start, range_end)? Compromissos de
/// duração zero contam no dia em que começam.
fn overlaps(o: &Occurrence, range_start: DateTime, range_end: DateTime) -> bool {
    o.start < range_end && (o.end > range_start || o.start >= range_start)
}

/// Inícios da série até o dia `last` (inclusive), em ordem.
fn starts(event: &Event, last: Date) -> Vec<DateTime> {
    match &event.recurrence {
        None => vec![event.start],
        Some(rule) => recurring_starts(event.start, rule, last),
    }
}

fn recurring_starts(first: DateTime, rule: &Recurrence, last: Date) -> Vec<DateTime> {
    let limit = rule.until.map_or(last, |until| until.min(last));
    let max_count = rule.count.map_or(usize::MAX, |n| n as usize);
    let mut found = Vec::new();
    for step in 0..MAX_STEPS {
        if found.len() >= max_count {
            break;
        }
        let Some(date) = nth_date(first.date, rule, step) else { continue };
        if date > limit {
            break;
        }
        found.push(DateTime { date, ..first });
    }
    found
}

/// A data do passo `step` da série; `None` quando ela não existe.
fn nth_date(first: Date, rule: &Recurrence, step: u32) -> Option<Date> {
    let n = i64::from(step) * i64::from(rule.interval);
    match rule.frequency {
        Frequency::Daily => Some(first.add_days(n)),
        Frequency::Weekly => Some(first.add_days(7 * n)),
        Frequency::Monthly => first.add_months_exact(n),
        Frequency::Yearly => first.add_months_exact(12 * n),
    }
}

#[cfg(test)]
mod tests;
