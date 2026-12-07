use super::*;
use crate::date::{Date, DateTime, Zone};

// Depende do fuso da máquina, então só confere a ida e volta de um instante
// fora de qualquer troca de horário de verão conhecida (dezembro, 20:45 UTC).
#[test]
fn local_round_trip_keeps_the_instant() {
    let instant = 1_796_589_900;
    assert_eq!(Local.to_unix(Local.from_unix(instant)), instant);
}

#[test]
fn local_from_unix_gives_a_valid_date() {
    let t = Local.from_unix(1_796_589_902);
    assert!(Date::new(t.date.year, t.date.month, t.date.day).is_some());
    assert!(t.hour < 24 && t.minute < 60);
    assert_eq!(Local.to_unix(DateTime::new(t.date, t.hour, t.minute)) % 60, 0);
}
