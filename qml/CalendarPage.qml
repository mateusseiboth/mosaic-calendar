import QtQuick
import Mosaic.Controls
import Mosaic.Calendar

// CALENDÁRIO: pivot dia | semana | mês | ano, todas em volta do mesmo dia
// em foco (`selected`). "hoje" volta para hoje; tocar num dia do mês abre o
// dia; tocar num mês do ano abre o mês.
Page {
    id: page

    property var calendar
    property var prefs
    property alias pivot: pivot

    // Relógio da tela: marca o dia de hoje e a linha da hora atual.
    property var now: new Date()
    readonly property var today: Dates.startOfDay(now)
    property var selected: Dates.startOfDay(new Date())

    Timer { interval: 30000; running: true; repeat: true; onTriggered: page.now = new Date() }

    function goToday() { selected = today }
    function openDay(day) { selected = Dates.startOfDay(day); pivot.goTo(0) }
    function openMonth(day) { selected = Dates.startOfDay(day); pivot.goTo(2) }
    function openEvent(uid, start) {
        page.stack.push(Qt.resolvedUrl("EventPage.qml"), { calendar: page.calendar, uid: uid, occurrenceStart: start })
    }
    function newEvent(start) {
        const when = start || Dates.suggestedStart(page.selected, new Date())
        page.stack.push(Qt.resolvedUrl("EditPage.qml"),
                        { calendar: page.calendar, start: when, defaultReminder: page.prefs ? page.prefs.defaultReminder : 15 })
    }
    // Para as capturas de tela: abre o primeiro compromisso do dia em foco.
    function openFirstEvent() {
        const key = Dates.dayKey(page.selected)
        const list = JSON.parse(page.calendar.occurrences(key, key))
        if (list.length > 0) openEvent(list[0].uid, list[0].start)
    }

    Rectangle { anchors.fill: parent; color: Theme.background }

    Pivot {
        id: pivot
        anchors { left: parent.left; right: parent.right; top: parent.top; bottom: bar.top }
        title: "Calendário"

        PivotItem {
            header: "dia"
            DayView {
                anchors.fill: parent
                calendar: page.calendar
                day: page.selected
                now: page.now
                onDayRequested: (day) => page.selected = day
                onEventClicked: (uid, start) => page.openEvent(uid, start)
                onSlotClicked: (start) => page.newEvent(start)
            }
        }
        PivotItem {
            header: "semana"
            WeekView {
                anchors.fill: parent
                calendar: page.calendar
                selected: page.selected
                today: page.today
                onWeekRequested: (day) => page.selected = day
                onDayClicked: (day) => page.openDay(day)
            }
        }
        PivotItem {
            header: "mês"
            MonthView {
                anchors.fill: parent
                calendar: page.calendar
                selected: page.selected
                today: page.today
                onMonthRequested: (day) => page.selected = day
                onDayClicked: (day) => page.openDay(day)
            }
        }
        PivotItem {
            header: "ano"
            YearView {
                anchors.fill: parent
                calendar: page.calendar
                selected: page.selected
                today: page.today
                onYearRequested: (day) => page.selected = day
                onMonthClicked: (day) => page.openMonth(day)
            }
        }
    }

    AppBar {
        id: bar
        buttons: [
            AppBarButton { icon: "calendar"; text: "hoje"; onClicked: page.goToday() },
            AppBarButton { icon: "add"; text: "novo"; onClicked: page.newEvent() }
        ]
        menuItems: [
            AppBarMenuItem {
                text: "configurações"
                onTriggered: page.stack.push(Qt.resolvedUrl("SettingsPage.qml"), { prefs: page.prefs })
            }
        ]
    }
}
