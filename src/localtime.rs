//! O fuso do sistema, pela libc (`mktime` / `localtime_r`): é a estratégia
//! `Zone` que o app usa. Respeita TZ e /etc/localtime, inclusive horário de
//! verão. Sem crate extra: só o `struct tm` declarado aqui.

use std::ffi::{c_char, c_int, c_long};

use crate::date::{Date, DateTime, Utc, Zone};

/// `struct tm` da glibc e da musl (os mesmos campos, na mesma ordem). Alguns
/// campos só existem para o layout bater.
#[repr(C)]
#[allow(dead_code)]
struct Tm {
    tm_sec: c_int,
    tm_min: c_int,
    tm_hour: c_int,
    tm_mday: c_int,
    tm_mon: c_int,
    tm_year: c_int,
    tm_wday: c_int,
    tm_yday: c_int,
    tm_isdst: c_int,
    tm_gmtoff: c_long,
    tm_zone: *const c_char,
}

// `time_t` é `long` no Linux (64 bits no aarch64 e no x86_64).
unsafe extern "C" {
    fn mktime(tm: *mut Tm) -> c_long;
    fn localtime_r(time: *const c_long, result: *mut Tm) -> *mut Tm;
}

fn blank_tm() -> Tm {
    Tm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 1,
        tm_mon: 0,
        tm_year: 70,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: -1,
        tm_gmtoff: 0,
        tm_zone: std::ptr::null(),
    }
}

pub struct Local;

impl Zone for Local {
    fn to_unix(&self, local: DateTime) -> i64 {
        let mut tm = Tm {
            tm_min: local.minute as c_int,
            tm_hour: local.hour as c_int,
            tm_mday: local.date.day as c_int,
            tm_mon: local.date.month as c_int - 1,
            tm_year: local.date.year - 1900,
            // -1: a libc decide se é horário de verão.
            tm_isdst: -1,
            ..blank_tm()
        };
        // SAFETY: `tm` é um struct tm válido, exclusivo durante a chamada.
        let unix = unsafe { mktime(&mut tm) };
        i64::from(unix)
    }

    fn from_unix(&self, unix: i64) -> DateTime {
        // No 64 bits sempre cabe; no 32 bits, fora do alcance do time_t cai no UTC.
        let Some(time) = c_long::try_from(unix).ok() else { return Utc.from_unix(unix) };
        let mut tm = blank_tm();
        // SAFETY: os dois ponteiros apontam para valores válidos desta função.
        let filled = unsafe { !localtime_r(&time, &mut tm).is_null() };
        let date = filled.then(|| Date::new(tm.tm_year + 1900, (tm.tm_mon + 1) as u32, tm.tm_mday as u32)).flatten();
        date.map(|d| DateTime::new(d, tm.tm_hour as u32, tm.tm_min as u32)).unwrap_or_else(|| Utc.from_unix(unix))
    }
}

#[cfg(test)]
mod tests;
