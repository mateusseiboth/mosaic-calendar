# mosaic-calendar

The Calendar app of **Mosaic**, a Linux phone shell with the look of Windows Phone 8.1 / 10 Mobile: the "dia", "semana", "mês" and "ano" pivot views, accent-coloured appointment blocks and the full-screen date and time pickers.

Screenshots use demo data: `MOSAIC_CALENDAR_DEMO=1 cargo run -- --screenshots=docs/screenshots` saves the day, week, month and year views, an appointment, the editor and both pickers (create `docs/screenshots` first).

| Mês | Dia | Semana | Compromisso |
|---|---|---|---|
| ![Mês](docs/screenshots/month.png) | ![Dia](docs/screenshots/day.png) | ![Semana](docs/screenshots/week.png) | ![Compromisso](docs/screenshots/event.png) |

## What works

- Pivot **CALENDÁRIO** with four views around the same focused day:
  - **dia**: the date written out, all-day appointments on top, then 24 hour rows with appointments as accent blocks (overlapping ones side by side). Swipe sideways for the previous/next day; tap an empty hour to create an appointment there. The pivot still changes view from its header strip.
  - **semana**: the seven rows of the week (Sunday first), each with the weekday, the day number (today in the accent colour) and the appointments summarised ("09:00  Reunião", "mais 2"). Swipe up/down for the next/previous week; tap a row to open that day.
  - **mês**: the month grid (six weeks), a mark on days with appointments, today filled with the accent colour, the focused day outlined. Tap a day to open it; swipe up/down to change month.
  - **ano**: twelve small months; days with appointments in the accent colour. Tap a month to open it; swipe up/down to change year.
- AppBar: "hoje" (back to today), "novo"; menu "configurações".
- Appointment details: big subject, "Quando", "Onde", "Lembrete", "Repetir", "Observações"; AppBar "editar" / "excluir" (deleting a repeating appointment deletes the whole series).
- New / edit appointment: assunto, local, quando (date and time pickers), duração ("30 minutos" … "2 horas", "dia inteiro"), lembrete ("nenhum", "5 minutos", "15 minutos", "30 minutos", "1 hora", "1 dia"), repetir ("uma vez", "todos os dias", "toda semana", "todo mês", "todo ano"), observações.
- `DatePicker.qml` / `TimePicker.qml` (with `PickerColumn.qml`): full-screen pickers in the Windows Phone style, three (date: day, month, year) or two (time: 0–23, 0–59) looping columns of squares, the chosen one in the accent colour, AppBar "concluído" / "cancelar", back cancels. They only depend on `Mosaic.Controls` and are meant to move to [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls).
- Configurações: turn reminders on or off, and the reminder new appointments start with (`~/.config/mosaic/calendar.ini`).

## Where appointments live

`~/.local/share/mosaic/calendar.ics` (`$XDG_DATA_HOME/mosaic/` when set), plain iCalendar (RFC 5545), written atomically (temporary file + rename). Read and written by hand in Rust (`src/ics.rs`, no calendar crate):

- `VEVENT` with `UID`, `DTSTAMP`, `DTSTART`, `DTEND` (or `DURATION` when reading), `SUMMARY`, `LOCATION`, `DESCRIPTION`, simple `RRULE` (`FREQ=DAILY|WEEKLY|MONTHLY|YEARLY`, `INTERVAL`, `COUNT`, `UNTIL`) and one `VALARM` with a `TRIGGER` relative to the start.
- Times are written as floating local time (`DTSTART:20261207T140000`), all-day appointments as dates (`DTSTART;VALUE=DATE:20261225`, `DTEND` the day after). When reading, `Z` (UTC) times are converted to local time and `TZID` times are taken as local time.
- Line folding at 75 octets (never splitting a UTF-8 character) and TEXT escaping (`\\`, `\;`, `\,`, `\n`).
- Properties the app doesn't use (`CATEGORIES`, `ATTENDEE`, `X-…`) are kept and written back as they came.
- Not supported: `BYDAY`/`BYMONTH`… (a rule repeats only by its frequency), `EXDATE`, `RECURRENCE-ID` overrides, `VTODO`, absolute alarms. `VTIMEZONE` and other components are dropped when the file is saved.

Dates are computed in Rust without chrono (`src/date.rs`: leap years, days per month, weekday, day arithmetic); the system time zone comes from the C library (`mktime` / `localtime_r`, `src/localtime.rs`), so TZ and daylight saving time are respected.

## Reminders for the shell

The app also writes `~/.local/share/mosaic/reminders.json` (same folder as `calendar.ics`), so the shell can show reminders as notifications even when the Calendar is closed:

```json
{
  "version": 1,
  "reminders": [
    {
      "id": "demo-reuniao@20261207T090000",
      "title": "Reunião de equipe",
      "when": 1796647500,
      "body": "07/12 09:00, Sala 3"
    }
  ]
}
```

- `when`: Unix time in seconds at which the reminder is due (the appointment start minus the reminder).
- `id`: `<UID>@<occurrence start, local, YYYYMMDDTHHMMSS>`. Stable for each occurrence of a repeating appointment: the shell should remember which ids it already showed and not show them again.
- `title`: the subject (`(sem assunto)` when empty). `body`: date and time (`07/12 14:00`, or `25/12, dia inteiro`), plus the place when there is one. Ready to show, in Portuguese.
- The list is sorted by `when` and covers from now to 30 days ahead (at most 200 entries). Reminders already due are not in it.
- The file is rewritten atomically when the app starts, after every change and every 15 minutes while the app is open. With reminders turned off in configurações it is written with an empty list.
- Readers must ignore unknown fields; a new `version` means an incompatible change.

## Building

Needs Rust, Qt 6 (Base, Declarative) and [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls) next to this repository:

```sh
git clone https://github.com/mateusseiboth/mosaic-controls
git clone https://github.com/mateusseiboth/mosaic-calendar
cd mosaic-calendar
cargo run                          # your calendar
MOSAIC_CALENDAR_DEMO=1 cargo run   # made-up appointments around today, nothing is saved
cargo test                         # iCalendar, RRULE expansion, dates, reminders
```

Install `target/release/mosaic-calendar` in `PATH` and `dist/org.mosaic.Calendar.desktop` in `/usr/share/applications`.

Part of Mosaic: see [mosaic-shell](https://github.com/mateusseiboth/mosaic-shell), [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls), [mosaic-messaging](https://github.com/mateusseiboth/mosaic-messaging) and [mosaic-settings](https://github.com/mateusseiboth/mosaic-settings).

## Not affiliated with Microsoft

Independent project inspired by the Windows Phone design; not affiliated with or endorsed by Microsoft. Windows Phone is a trademark of Microsoft Corporation.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
