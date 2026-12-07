import QtQuick
import Mosaic.Controls
import Mosaic.Calendar

// Novo compromisso / editar compromisso: assunto, local, quando (data e
// hora pelos seletores em tela cheia), duração, lembrete, repetir e
// observações. Com `uid` vazio é um compromisso novo, começando em `start`.
Page {
    id: page

    property var calendar
    property string uid
    property var start                 // Date sugerido para um compromisso novo
    property int defaultReminder: 15

    readonly property bool isNew: uid.length === 0

    // O formulário.
    property string summary
    property string place
    property string notes
    property var when: new Date()
    property bool allDay: false
    property int duration: 60
    property int reminder: 15
    property string repeat: ""

    Component.onCompleted: load()

    function load() {
        const saved = isNew ? ({}) : JSON.parse(calendar.findEvent(uid))
        if (saved.uid === undefined) return loadNew()
        summary = saved.summary
        place = saved.location
        notes = saved.description
        when = Dates.parse(saved.start)
        allDay = saved.all_day
        duration = saved.duration
        reminder = saved.reminder
        repeat = saved.repeat
    }
    function loadNew() {
        when = start || Dates.suggestedStart(new Date(), new Date())
        allDay = false
        duration = 60
        reminder = defaultReminder
        repeat = ""
    }

    function save() {
        const form = {
            uid: page.uid,
            summary: subject.text,
            location: placeBox.text,
            description: notesBox.text,
            start: Dates.dateTimeKey(page.when),
            all_day: page.allDay,
            duration: page.duration,
            reminder: page.reminder,
            repeat: page.repeat
        }
        const saved = page.calendar.saveEvent(JSON.stringify(form))
        if (saved.length > 0) page.stack.pop()
    }

    // Usados também pelas capturas de tela (Main.qml).
    function showDatePicker() { datePicker.show(page.when) }
    function showTimePicker() { timePicker.show(page.when.getHours(), page.when.getMinutes()) }
    function closePickers() {
        datePicker.open = false
        timePicker.open = false
        durationPicker.open = false
        reminderPicker.open = false
        repeatPicker.open = false
    }

    function durationIndex() {
        if (allDay) return Dates.durationChoices.findIndex(c => c.allDay)
        return Dates.durationChoices.findIndex(c => !c.allDay && c.minutes === duration)
    }

    Rectangle { anchors.fill: parent; color: Theme.background }

    Label {
        id: title
        x: Theme.pageMargin
        y: Theme.margin
        text: page.isNew ? "novo compromisso" : "editar compromisso"
        textStyle: "title"
    }

    Flickable {
        id: scroller
        anchors { top: title.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right; bottom: bar.top }
        contentHeight: fields.height + Theme.pageMargin
        clip: true

        Column {
            id: fields
            x: Theme.pageMargin
            width: parent.width - Theme.pageMargin * 2
            spacing: Theme.margin * 1.5

            TextBox {
                id: subject
                width: parent.width
                header: "Assunto"
                text: page.summary
            }
            TextBox {
                id: placeBox
                width: parent.width
                header: "Local"
                text: page.place
            }

            Item {
                width: parent.width
                height: dateField.height
                PickerField {
                    id: dateField
                    width: page.allDay ? parent.width : parent.width * 0.6 - Theme.margin / 2
                    header: "Quando"
                    text: Dates.weekdaysShort[page.when.getDay()] + ", " + Dates.shortDate(page.when)
                    onClicked: page.showDatePicker()
                }
                PickerField {
                    visible: !page.allDay
                    anchors.right: parent.right
                    width: parent.width * 0.4 - Theme.margin / 2
                    header: " "
                    text: Dates.time(page.when)
                    onClicked: page.showTimePicker()
                }
            }

            PickerField {
                width: parent.width
                header: "Duração"
                text: Dates.durationLabel(page.duration, page.allDay)
                onClicked: { durationPicker.currentIndex = page.durationIndex(); durationPicker.show() }
            }
            PickerField {
                width: parent.width
                header: "Lembrete"
                text: Dates.reminderLabel(page.reminder)
                onClicked: {
                    reminderPicker.currentIndex = Dates.reminderChoices.findIndex(c => c.minutes === page.reminder)
                    reminderPicker.show()
                }
            }
            PickerField {
                width: parent.width
                header: "Repetir"
                text: Dates.repeatLabel(page.repeat)
                onClicked: {
                    repeatPicker.currentIndex = Dates.repeatChoices.findIndex(c => c.key === page.repeat)
                    repeatPicker.show()
                }
            }
            NoteBox {
                id: notesBox
                width: parent.width
                header: "Observações"
                text: page.notes
            }
        }
    }

    AppBar {
        id: bar
        buttons: [
            AppBarButton { icon: "checkmark"; text: "salvar"; onClicked: page.save() },
            AppBarButton { icon: "dismiss"; text: "cancelar"; onClicked: page.stack.pop() }
        ]
    }

    // ---- Seletores em tela cheia

    DatePicker {
        id: datePicker
        // Troca só o dia; a hora fica.
        onAccepted: (date) => page.when = new Date(date.getFullYear(), date.getMonth(), date.getDate(),
                                                   page.when.getHours(), page.when.getMinutes())
    }
    TimePicker {
        id: timePicker
        onAccepted: (hour, minute) => page.when = new Date(page.when.getFullYear(), page.when.getMonth(),
                                                           page.when.getDate(), hour, minute)
    }
    ListPicker {
        id: durationPicker
        title: "duração"
        model: Dates.durationChoices.map(c => c.label)
        onPicked: (i) => {
            const choice = Dates.durationChoices[i]
            page.allDay = choice.allDay
            page.duration = choice.minutes
        }
    }
    ListPicker {
        id: reminderPicker
        title: "lembrete"
        model: Dates.reminderChoices.map(c => c.label)
        onPicked: (i) => page.reminder = Dates.reminderChoices[i].minutes
    }
    ListPicker {
        id: repeatPicker
        title: "repetir"
        model: Dates.repeatChoices.map(c => c.label)
        onPicked: (i) => page.repeat = Dates.repeatChoices[i].key
    }
}
