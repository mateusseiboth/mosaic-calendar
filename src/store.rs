//! Onde os compromissos moram: `~/.local/share/mosaic/calendar.ics` (ou
//! `$XDG_DATA_HOME/mosaic/`), e o `reminders.json` que o shell lê. As duas
//! gravações são atômicas (arquivo temporário + rename).

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use crate::date::{Date, DateTime, Utc, Zone};
use crate::event::{Event, Frequency, Recurrence};
use crate::ics::{parse_calendar, serialize_calendar};
use crate::localtime::Local;
use crate::reminders::{to_json, upcoming};

pub const CALENDAR_FILE: &str = "calendar.ics";
pub const REMINDERS_FILE: &str = "reminders.json";

#[derive(Default)]
pub struct Store {
    pub events: Vec<Event>,
    /// Lembretes desligados nas configurações: o reminders.json fica vazio.
    pub reminders_enabled: bool,
    dir: PathBuf,
    demo: bool,
}

impl Store {
    pub fn open() -> Self {
        let demo = std::env::var("MOSAIC_CALENDAR_DEMO").as_deref() == Ok("1");
        let dir = data_dir();
        let events = match demo {
            true => demo_events(Local.from_unix(now()).date),
            false => load(&dir.join(CALENDAR_FILE)),
        };
        Self { events, reminders_enabled: true, dir, demo }
    }

    /// Grava o calendário e os lembretes. No modo demonstração, nada.
    pub fn save(&self) -> io::Result<()> {
        if self.demo {
            return Ok(());
        }
        let text = serialize_calendar(&self.events, Utc.from_unix(now()));
        write_atomic(&self.dir.join(CALENDAR_FILE), &text)?;
        self.save_reminders()
    }

    pub fn save_reminders(&self) -> io::Result<()> {
        if self.demo {
            return Ok(());
        }
        let list = match self.reminders_enabled {
            true => upcoming(&self.events, now(), &Local),
            false => Vec::new(),
        };
        write_atomic(&self.dir.join(REMINDERS_FILE), &to_json(&list))
    }

    pub fn find(&self, uid: &str) -> Option<&Event> {
        self.events.iter().find(|e| e.uid == uid)
    }

    /// Troca o compromisso de mesmo uid, ou acrescenta.
    pub fn upsert(&mut self, event: Event) {
        match self.events.iter_mut().find(|e| e.uid == event.uid) {
            Some(slot) => *slot = event,
            None => self.events.push(event),
        }
    }

    /// Tira o compromisso (a série inteira, se repete).
    pub fn remove(&mut self, uid: &str) {
        self.events.retain(|e| e.uid != uid);
    }
}

pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Identificador único do VEVENT: instante em nanossegundos, processo e um
/// contador, para dois compromissos criados no mesmo instante não colidirem.
pub fn new_uid() -> String {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let serial = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{nanos:x}-{:x}-{serial}@mosaic", std::process::id())
}

fn data_dir() -> PathBuf {
    std::env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/share"))
        .join("mosaic")
}

fn load(path: &Path) -> Vec<Event> {
    fs::read_to_string(path).map(|text| parse_calendar(&text, &Local)).unwrap_or_default()
}

/// Grava num temporário ao lado e renomeia por cima: quem lê (o shell) nunca
/// vê meio arquivo.
fn write_atomic(path: &Path, content: &str) -> io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let temporary = dir.join(format!(".{name}.tmp"));
    let mut file = fs::File::create(&temporary)?;
    file.write_all(content.as_bytes())?;
    file.sync_all()?;
    fs::rename(&temporary, path)
}

// ---------------------------------------------------------------------------
// Dados de demonstração (MOSAIC_CALENDAR_DEMO=1), em volta de `today`.

struct DemoEvent {
    uid: &'static str,
    summary: &'static str,
    location: &'static str,
    day: i64,
    /// (hora, minuto, duração em minutos); `None` = dia inteiro.
    time: Option<(u32, u32, i64)>,
    days: i64,
    repeat: Option<Frequency>,
    reminder: Option<i64>,
}

const DEMO: [DemoEvent; 9] = [
    DemoEvent { uid: "demo-reuniao", summary: "Reunião de equipe", location: "Sala 3", day: 0, time: Some((9, 0, 60)), days: 1, repeat: Some(Frequency::Weekly), reminder: Some(15) },
    DemoEvent { uid: "demo-almoco", summary: "Almoço com a Ana", location: "Restaurante Tia Maria", day: 0, time: Some((12, 30, 60)), days: 1, repeat: None, reminder: Some(30) },
    DemoEvent { uid: "demo-revisao", summary: "Revisão do projeto", location: "", day: 0, time: Some((13, 0, 90)), days: 1, repeat: None, reminder: None },
    DemoEvent { uid: "demo-academia", summary: "Academia", location: "", day: -1, time: Some((18, 0, 60)), days: 1, repeat: Some(Frequency::Daily), reminder: None },
    DemoEvent { uid: "demo-cinema", summary: "Cinema", location: "Shopping Campo Grande", day: 1, time: Some((20, 0, 120)), days: 1, repeat: None, reminder: Some(60) },
    DemoEvent { uid: "demo-dentista", summary: "Dentista", location: "Clínica Sorriso", day: 2, time: Some((15, 0, 30)), days: 1, repeat: None, reminder: Some(60) },
    DemoEvent { uid: "demo-relatorio", summary: "Entrega do relatório", location: "", day: -3, time: Some((17, 0, 0)), days: 1, repeat: None, reminder: None },
    DemoEvent { uid: "demo-aniversario", summary: "Aniversário da mãe", location: "", day: 5, time: None, days: 1, repeat: Some(Frequency::Yearly), reminder: Some(1440) },
    DemoEvent { uid: "demo-viagem", summary: "Viagem a Bonito", location: "Bonito, MS", day: 9, time: None, days: 3, repeat: None, reminder: Some(1440) },
];

pub fn demo_events(today: Date) -> Vec<Event> {
    DEMO.iter().map(|demo| build_demo(demo, today)).collect()
}

fn build_demo(demo: &DemoEvent, today: Date) -> Event {
    let date = today.add_days(demo.day);
    let (start, minutes) = match demo.time {
        Some((hour, minute, minutes)) => (DateTime::new(date, hour, minute), minutes),
        None => (DateTime::at_midnight(date), demo.days * 1440),
    };
    Event {
        uid: demo.uid.to_string(),
        summary: demo.summary.to_string(),
        location: demo.location.to_string(),
        description: match demo.uid {
            "demo-reuniao" => "Pauta: metas do trimestre e férias da equipe.".to_string(),
            _ => String::new(),
        },
        start,
        end: start.add_minutes(minutes),
        all_day: demo.time.is_none(),
        recurrence: demo.repeat.map(|frequency| Recurrence { frequency, interval: 1, count: None, until: None }),
        reminder: demo.reminder,
        extra: Vec::new(),
    }
}

#[cfg(test)]
mod tests;
