use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

fn main() {
    let pages = [
        "qml/Main.qml",
        "qml/CalendarPage.qml",
        "qml/DayView.qml",
        "qml/WeekView.qml",
        "qml/MonthView.qml",
        "qml/YearView.qml",
        "qml/MiniMonth.qml",
        "qml/EventPage.qml",
        "qml/EditPage.qml",
        "qml/SettingsPage.qml",
        "qml/PickerField.qml",
        "qml/NoteBox.qml",
        "qml/ListPicker.qml",
        "qml/PickerColumn.qml",
        "qml/DatePicker.qml",
        "qml/TimePicker.qml",
    ]
    .map(QmlFile::from);
    let files = pages.into_iter().chain([QmlFile::from("qml/Dates.qml").singleton(true)]);
    CxxQtBuilder::new_qml_module(QmlModule::new("Mosaic.Calendar").qml_files(files))
        .qt_module("Quick")
        .include_dir("include")
        .file("src/bridge.rs")
        .build();
}
