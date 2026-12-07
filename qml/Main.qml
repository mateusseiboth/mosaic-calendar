import QtQuick
import QtQuick.Window
import QtCore
import Mosaic.Controls
import Mosaic.Calendar

Window {
    id: win
    width: 432
    height: 960
    visible: true
    visibility: Qt.platform.pluginName === "eglfs" ? Window.FullScreen : Window.Windowed
    color: Theme.background
    title: "Calendário"

    CalendarStore { id: calendar }

    // Preferências do app: ~/.config/mosaic/calendar.ini
    Settings {
        id: prefs
        location: StandardPaths.writableLocation(StandardPaths.ConfigLocation) + "/mosaic/calendar.ini"
        category: "calendar"
        property bool reminders: true
        property int defaultReminder: 15
        onRemindersChanged: calendar.setRemindersEnabled(reminders)
    }
    Component.onCompleted: calendar.setRemindersEnabled(prefs.reminders)

    // A janela de lembretes anda com o relógio: reescreve o reminders.json
    // de tempos em tempos enquanto o app está aberto.
    Timer {
        interval: 15 * 60 * 1000
        repeat: true
        running: true
        onTriggered: calendar.refreshReminders()
    }

    PageStack {
        id: stack
        anchors.fill: parent
        anchors.topMargin: Qt.platform.pluginName === "wayland" ? 0 : 26
        Component.onCompleted: push(Qt.resolvedUrl("CalendarPage.qml"), { calendar: calendar, prefs: prefs })
    }

    MessageBox {
        id: failure
        title: "Algo deu errado"
        buttons: ["ok"]
    }
    Connections {
        target: calendar
        function onFailed(message) { failure.message = message; failure.show() }
    }

    // Development: `--screenshots=<dir>` walks through the main screens.
    Timer {
        readonly property string dir: {
            const a = Qt.application.arguments.find(s => s.startsWith("--screenshots="))
            return a ? a.split("=")[1] : ""
        }
        property int step: 0
        interval: 1300
        repeat: true
        running: dir.length > 0
        onTriggered: {
            const save = n => win.contentItem.grabToImage(r => r.saveToFile(dir + "/" + n + ".png"))
            const page = () => stack.get(0)
            const steps = [
                () => save("day"),
                () => page().pivot.goTo(1),
                () => save("week"),
                () => page().pivot.goTo(2),
                () => save("month"),
                () => page().pivot.goTo(3),
                () => save("year"),
                () => { page().pivot.goTo(0); page().openFirstEvent() },
                () => save("event"),
                () => { stack.pop(); page().newEvent() },
                () => save("new"),
                () => stack.currentItem.showDatePicker(),
                () => save("date-picker"),
                () => { stack.currentItem.closePickers(); stack.currentItem.showTimePicker() },
                () => save("time-picker"),
            ]
            if (step < steps.length) steps[step]()
            else Qt.quit()
            step++
        }
    }
}
