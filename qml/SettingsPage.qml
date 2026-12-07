import QtQuick
import Mosaic.Controls
import Mosaic.Calendar

// Configurações do Calendário: lembretes ligados ou não e o lembrete que um
// compromisso novo já traz.
Page {
    id: page

    property var prefs

    Rectangle { anchors.fill: parent; color: Theme.background }

    Label { id: title; x: Theme.pageMargin; y: Theme.margin; text: "Calendário"; textStyle: "title" }
    Label {
        id: header
        x: Theme.pageMargin - 2
        anchors.top: title.bottom
        anchors.topMargin: -4
        text: "configurações"
        textStyle: "huge"
    }

    Column {
        anchors { top: header.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right; margins: Theme.pageMargin }
        spacing: Theme.margin * 2

        ToggleSwitch {
            width: parent.width
            header: "Lembretes de compromissos"
            checked: page.prefs ? page.prefs.reminders : true
            autoToggle: false
            onToggled: page.prefs.reminders = !page.prefs.reminders
        }
        PickerField {
            width: parent.width
            header: "Lembrete padrão"
            text: Dates.reminderLabel(page.prefs ? page.prefs.defaultReminder : 15)
            onClicked: {
                reminderPicker.currentIndex = Dates.reminderChoices.findIndex(c => c.minutes === page.prefs.defaultReminder)
                reminderPicker.show()
            }
        }
    }

    ListPicker {
        id: reminderPicker
        title: "lembrete padrão"
        model: Dates.reminderChoices.map(c => c.label)
        onPicked: (i) => page.prefs.defaultReminder = Dates.reminderChoices[i].minutes
    }
}
