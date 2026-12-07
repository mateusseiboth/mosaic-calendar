use super::*;
use crate::date::Date;

fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("mosaic-calendar-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

#[test]
fn atomic_write_creates_the_folder_and_leaves_no_temporary_file() {
    let dir = scratch_dir("atomic");
    let path = dir.join("calendar.ics");
    write_atomic(&path, "primeiro").expect("gravação");
    write_atomic(&path, "segundo").expect("regravação");
    assert_eq!(fs::read_to_string(&path).expect("leitura"), "segundo");
    let names: Vec<String> = fs::read_dir(&dir)
        .expect("pasta")
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec!["calendar.ics".to_string()]);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn uids_are_unique() {
    let a = new_uid();
    let b = new_uid();
    assert_ne!(a, b);
    assert!(a.ends_with("@mosaic"));
}

#[test]
fn upsert_replaces_by_uid_and_remove_deletes() {
    let today = Date::new(2026, 12, 7).expect("data válida");
    let mut store = Store { events: demo_events(today), ..Store::default() };
    let total = store.events.len();
    let mut changed = store.events[0].clone();
    changed.summary = "Outro assunto".into();
    store.upsert(changed.clone());
    assert_eq!(store.events.len(), total);
    assert_eq!(store.find(&changed.uid), Some(&changed));
    store.remove(&changed.uid);
    assert_eq!(store.events.len(), total - 1);
    assert_eq!(store.find(&changed.uid), None);
}

#[test]
fn demo_events_are_well_formed() {
    let today = Date::new(2026, 12, 7).expect("data válida");
    let events = demo_events(today);
    assert!(events.len() >= 6);
    assert!(events.iter().all(|e| e.end >= e.start && !e.uid.is_empty()));
    let mut uids: Vec<&str> = events.iter().map(|e| e.uid.as_str()).collect();
    uids.sort_unstable();
    uids.dedup();
    assert_eq!(uids.len(), events.len());
}

#[test]
fn saving_in_demo_mode_writes_nothing() {
    let dir = scratch_dir("demo");
    let store = Store { demo: true, dir: dir.clone(), ..Store::default() };
    store.save().expect("modo demonstração não falha");
    assert!(!dir.exists());
}

#[test]
fn saves_calendar_and_reminders() {
    let dir = scratch_dir("save");
    let today = Date::new(2026, 12, 7).expect("data válida");
    let store = Store { events: demo_events(today), dir: dir.clone(), reminders_enabled: true, ..Store::default() };
    store.save().expect("gravação");
    let text = fs::read_to_string(dir.join(CALENDAR_FILE)).expect("calendar.ics");
    assert!(text.starts_with("BEGIN:VCALENDAR\r\n"));
    let reminders: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.join(REMINDERS_FILE)).expect("reminders.json")).expect("JSON");
    assert_eq!(reminders["version"], 1);
    let _ = fs::remove_dir_all(&dir);
}
