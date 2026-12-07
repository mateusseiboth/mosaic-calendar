//! Datas civis no calendário gregoriano, sem fuso: ano bissexto, dias do
//! mês, dia da semana (0 = domingo) e contas de dias, meses e minutos.
//!
//! As conversões dia <-> número de dias desde 1970-01-01 usam os algoritmos
//! `days_from_civil` / `civil_from_days` de Howard Hinnant.

/// Um dia do calendário.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

/// Hora "de parede", sem fuso (o que o iCalendar chama de hora flutuante).
/// A ordem dos campos dá a ordenação cronológica.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateTime {
    pub date: Date,
    pub hour: u32,
    pub minute: u32,
}

/// Estratégia de fuso: converte a hora de parede em instante Unix e vice-versa.
/// `Utc` serve aos testes; o app usa `localtime::Local`.
pub trait Zone {
    fn to_unix(&self, local: DateTime) -> i64;
    fn from_unix(&self, unix: i64) -> DateTime;
}

pub struct Utc;

impl Zone for Utc {
    fn to_unix(&self, local: DateTime) -> i64 {
        local.to_minutes() * 60
    }

    fn from_unix(&self, unix: i64) -> DateTime {
        DateTime::from_minutes(unix.div_euclid(60))
    }
}

const MINUTES_PER_DAY: i64 = 1440;
const DAYS_IN_MONTH: [u32; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
/// 1970-01-01 foi uma quinta-feira.
#[cfg_attr(not(test), allow(dead_code))]
const EPOCH_WEEKDAY: i64 = 4;

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// Dias do mês (1 a 12). Fora disso, devolve o de dezembro/janeiro mais próximo.
pub fn days_in_month(year: i32, month: u32) -> u32 {
    let leap_day = u32::from(month == 2 && is_leap_year(year));
    DAYS_IN_MONTH[(month.clamp(1, 12) - 1) as usize] + leap_day
}

/// Só dígitos ASCII (rejeita "+1", " 1" e vazio, que `parse` aceitaria ou não).
fn parse_digits(text: &str) -> Option<u32> {
    let digits_only = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    digits_only.then(|| text.parse().ok()).flatten()
}

/// Ano e mês `n` meses depois (n pode ser negativo).
fn shift_month(year: i32, month: u32, n: i64) -> (i32, u32) {
    let total = i64::from(year) * 12 + i64::from(month) - 1 + n;
    (total.div_euclid(12) as i32, total.rem_euclid(12) as u32 + 1)
}

impl Date {
    pub fn new(year: i32, month: u32, day: u32) -> Option<Date> {
        let valid = (1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month);
        valid.then_some(Date { year, month, day })
    }

    /// Dia a partir do número de dias desde 1970-01-01.
    pub fn from_days(days: i64) -> Date {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097; // [0, 146096]
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365], com março = 0
        let mp = (5 * doy + 2) / 153; // [0, 11], com março = 0
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = (mp + 2) % 12 + 1;
        let year = yoe + era * 400 + i64::from(month <= 2);
        Date { year: year as i32, month: month as u32, day: day as u32 }
    }

    /// Número de dias desde 1970-01-01 (negativo antes).
    pub fn to_days(self) -> i64 {
        let year = i64::from(self.year) - i64::from(self.month <= 2);
        let era = year.div_euclid(400);
        let yoe = year - era * 400; // [0, 399]
        let mp = (i64::from(self.month) + 9) % 12; // março = 0
        let doy = (153 * mp + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// Dia da semana, 0 = domingo ... 6 = sábado. (As telas usam o Date do
    /// QML; aqui serve aos testes e a quem precisar no Rust.)
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn weekday(self) -> u32 {
        (self.to_days() + EPOCH_WEEKDAY).rem_euclid(7) as u32
    }

    pub fn add_days(self, n: i64) -> Date {
        Date::from_days(self.to_days() + n)
    }

    /// O mesmo dia `n` meses depois; `None` quando ele não existe no mês de
    /// chegada (31 de abril, 29 de fevereiro fora de ano bissexto).
    pub fn add_months_exact(self, n: i64) -> Option<Date> {
        let (year, month) = shift_month(self.year, self.month, n);
        Date::new(year, month, self.day)
    }

    /// O mesmo dia `n` meses depois, recuado para o último dia do mês quando
    /// não existe (31/01 + 1 mês = 28/02).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn add_months_clamped(self, n: i64) -> Date {
        let (year, month) = shift_month(self.year, self.month, n);
        Date { year, month, day: self.day.min(days_in_month(year, month)) }
    }

    /// "AAAAMMDD", o formato DATE do iCalendar.
    pub fn parse_compact(text: &str) -> Option<Date> {
        let well_formed = text.len() == 8 && text.bytes().all(|b| b.is_ascii_digit());
        if !well_formed {
            return None;
        }
        let year = parse_digits(&text[0..4])? as i32;
        Date::new(year, parse_digits(&text[4..6])?, parse_digits(&text[6..8])?)
    }

    /// "AAAA-MM-DD", o formato que as telas usam.
    pub fn parse_iso(text: &str) -> Option<Date> {
        let bytes = text.as_bytes();
        let well_formed = text.is_ascii() && text.len() == 10 && bytes[4] == b'-' && bytes[7] == b'-';
        if !well_formed {
            return None;
        }
        Date::parse_compact(&format!("{}{}{}", &text[0..4], &text[5..7], &text[8..10]))
    }

    pub fn to_compact(self) -> String {
        format!("{:04}{:02}{:02}", self.year, self.month, self.day)
    }

    pub fn to_iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl DateTime {
    pub fn new(date: Date, hour: u32, minute: u32) -> DateTime {
        DateTime { date, hour, minute }
    }

    pub fn at_midnight(date: Date) -> DateTime {
        DateTime::new(date, 0, 0)
    }

    /// Minutos desde 1970-01-01 00:00 (da hora de parede, sem fuso).
    pub fn to_minutes(self) -> i64 {
        self.date.to_days() * MINUTES_PER_DAY + i64::from(self.hour) * 60 + i64::from(self.minute)
    }

    pub fn from_minutes(minutes: i64) -> DateTime {
        let date = Date::from_days(minutes.div_euclid(MINUTES_PER_DAY));
        let rest = minutes.rem_euclid(MINUTES_PER_DAY);
        DateTime::new(date, (rest / 60) as u32, (rest % 60) as u32)
    }

    pub fn add_minutes(self, n: i64) -> DateTime {
        DateTime::from_minutes(self.to_minutes() + n)
    }

    /// "AAAAMMDDTHHMMSS" (ou "...THHMM"); os segundos são descartados.
    /// Um "Z" final deve ser tirado antes (ver `ics`).
    pub fn parse_compact(text: &str) -> Option<DateTime> {
        let (date, time) = text.split_once('T')?;
        let well_formed = time.is_ascii() && (time.len() == 4 || time.len() == 6);
        if !well_formed {
            return None;
        }
        build_time(Date::parse_compact(date)?, &time[0..2], &time[2..4])
    }

    /// "AAAA-MM-DDTHH:MM", o formato que as telas usam.
    pub fn parse_iso(text: &str) -> Option<DateTime> {
        let (date, time) = text.split_once('T')?;
        let well_formed = time.is_ascii() && time.len() == 5 && time.as_bytes()[2] == b':';
        if !well_formed {
            return None;
        }
        build_time(Date::parse_iso(date)?, &time[0..2], &time[3..5])
    }

    pub fn to_compact(self) -> String {
        format!("{}T{:02}{:02}00", self.date.to_compact(), self.hour, self.minute)
    }

    pub fn to_iso(self) -> String {
        format!("{}T{:02}:{:02}", self.date.to_iso(), self.hour, self.minute)
    }
}

fn build_time(date: Date, hour: &str, minute: &str) -> Option<DateTime> {
    let (hour, minute) = (parse_digits(hour)?, parse_digits(minute)?);
    (hour < 24 && minute < 60).then_some(DateTime::new(date, hour, minute))
}

#[cfg(test)]
mod tests;
