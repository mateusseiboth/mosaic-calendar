//! `CalendarStore` QML element: consultas das visões (ocorrências, dias com
//! compromisso) em JSON, e gravar / excluir compromissos. Tudo roda na thread
//! do Qt: o arquivo é pequeno e a gravação é rápida.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("app_id.h");
        fn set_desktop_file_name(name: &QString);
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        /// Sobe a cada alteração; as visões leem para refazer as consultas.
        #[qproperty(i32, revision)]
        type CalendarStore = super::CalendarStoreRust;

        /// JSON das ocorrências entre dois dias "AAAA-MM-DD" (inclusive), em ordem.
        #[qinvokable]
        fn occurrences(self: &CalendarStore, from: &QString, to: &QString) -> QString;
        /// JSON com os dias "AAAA-MM-DD" que têm algum compromisso.
        #[qinvokable]
        fn busy_days(self: &CalendarStore, from: &QString, to: &QString) -> QString;
        /// JSON do compromisso (a série, não uma ocorrência) no formato do
        /// editor; "{}" se não existe.
        #[qinvokable]
        fn find_event(self: &CalendarStore, uid: &QString) -> QString;
        /// Grava o compromisso descrito pelo JSON do editor e devolve o uid
        /// ("" se não deu).
        #[qinvokable]
        fn save_event(self: Pin<&mut CalendarStore>, json: &QString) -> QString;
        #[qinvokable]
        fn delete_event(self: Pin<&mut CalendarStore>, uid: &QString);
        /// Liga ou desliga os lembretes (reescreve reminders.json).
        #[qinvokable]
        fn set_reminders_enabled(self: Pin<&mut CalendarStore>, enabled: bool);
        /// Recalcula reminders.json: a janela de lembretes anda com o relógio.
        #[qinvokable]
        fn refresh_reminders(self: &CalendarStore);

        #[qsignal]
        fn failed(self: Pin<&mut CalendarStore>, message: &QString);
    }

    impl cxx_qt::Initialize for CalendarStore {}
}

use core::pin::Pin;

use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use serde::Serialize;

use crate::date::Date;
use crate::event::Event;
use crate::form::{EventForm, from_form, to_form};
use crate::recurrence::{Occurrence, busy_days, occurrences};
use crate::store::{self, Store};

const SAVE_FAILED: &str = "Não foi possível salvar o compromisso.";
const INVALID_EVENT: &str = "Confira a data e a hora do compromisso.";

#[derive(Default)]
pub struct CalendarStoreRust {
    revision: i32,
    store: Store,
}

/// Uma ocorrência como as visões usam.
#[derive(Serialize)]
struct OccurrenceView<'a> {
    uid: &'a str,
    summary: &'a str,
    location: &'a str,
    all_day: bool,
    /// "AAAA-MM-DDTHH:MM", hora local.
    start: String,
    end: String,
    recurring: bool,
    reminder: Option<i64>,
}

fn build_view<'a>(event: &'a Event, occurrence: &Occurrence) -> OccurrenceView<'a> {
    OccurrenceView {
        uid: &event.uid,
        summary: &event.summary,
        location: &event.location,
        all_day: event.all_day,
        start: occurrence.start.to_iso(),
        end: occurrence.end.to_iso(),
        recurring: event.recurrence.is_some(),
        reminder: event.reminder,
    }
}

fn parse_range(from: &QString, to: &QString) -> Option<(Date, Date)> {
    let (from, to) = (Date::parse_iso(&from.to_string())?, Date::parse_iso(&to.to_string())?);
    (from <= to).then_some((from, to))
}

fn to_json_or(value: &impl Serialize, fallback: &str) -> QString {
    QString::from(&serde_json::to_string(value).unwrap_or_else(|_| fallback.to_string()))
}

impl cxx_qt::Initialize for qobject::CalendarStore {
    fn initialize(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().store = Store::open();
        // Erro aqui não interrompe nada: a próxima gravação tenta de novo.
        let _ = self.store.save_reminders();
    }
}

impl qobject::CalendarStore {
    fn occurrences(&self, from: &QString, to: &QString) -> QString {
        let Some((from, to)) = parse_range(from, to) else { return QString::from("[]") };
        let views: Vec<OccurrenceView> = occurrences(&self.store.events, from, to)
            .into_iter()
            .map(|(event, occurrence)| build_view(event, &occurrence))
            .collect();
        to_json_or(&views, "[]")
    }

    fn busy_days(&self, from: &QString, to: &QString) -> QString {
        let Some((from, to)) = parse_range(from, to) else { return QString::from("[]") };
        let days: Vec<String> = busy_days(&self.store.events, from, to).into_iter().map(Date::to_iso).collect();
        to_json_or(&days, "[]")
    }

    fn find_event(&self, uid: &QString) -> QString {
        let uid = uid.to_string();
        let Some(event) = self.store.find(&uid) else { return QString::from("{}") };
        to_json_or(&to_form(event), "{}")
    }

    fn save_event(mut self: Pin<&mut Self>, json: &QString) -> QString {
        let form: Option<EventForm> = serde_json::from_str(&json.to_string()).ok();
        let previous = form.as_ref().and_then(|f| self.store.find(&f.uid).cloned());
        let event = form.and_then(|f| from_form(&f, previous.as_ref(), store::new_uid));
        let Some(event) = event else {
            self.as_mut().failed(&QString::from(INVALID_EVENT));
            return QString::default();
        };
        let uid = event.uid.clone();
        self.as_mut().rust_mut().store.upsert(event);
        self.as_mut().commit();
        QString::from(&uid)
    }

    fn delete_event(mut self: Pin<&mut Self>, uid: &QString) {
        let uid = uid.to_string();
        self.as_mut().rust_mut().store.remove(&uid);
        self.as_mut().commit();
    }

    fn set_reminders_enabled(mut self: Pin<&mut Self>, enabled: bool) {
        self.as_mut().rust_mut().store.reminders_enabled = enabled;
        let _ = self.store.save_reminders();
    }

    fn refresh_reminders(&self) {
        let _ = self.store.save_reminders();
    }

    /// Grava e avisa as visões. Se a gravação falhar, a alteração continua na
    /// memória e a tela mostra o erro.
    fn commit(mut self: Pin<&mut Self>) {
        let saved = self.store.save();
        let next = self.revision + 1;
        self.as_mut().set_revision(next);
        if saved.is_err() {
            self.as_mut().failed(&QString::from(SAVE_FAILED));
        }
    }
}
