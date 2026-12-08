import QtQuick
import Mosaic.Controls
import Mosaic.Calendar

// Visão "semana": as sete linhas da semana (domingo a sábado) com os
// compromissos resumidos. Tocar num dia abre a visão dia; deslizar para cima
// ou para baixo troca a semana.
Item {
    id: view

    property var calendar
    property var selected: Dates.startOfDay(new Date())
    property var today: Dates.startOfDay(new Date())

    signal weekRequested(var day)
    signal dayClicked(var day)

    readonly property var first: Dates.startOfWeek(selected)
    readonly property var items: {
        if (!calendar || calendar.revision < 0) return []
        return JSON.parse(calendar.occurrences(Dates.dayKey(first), Dates.dayKey(Dates.addDays(first, 6))))
    }
    readonly property real rowHeight: (days.height - 6 * days.spacing) / 7
    // Quantas linhas de compromisso cabem numa linha da semana.
    readonly property int linesPerRow: Math.max(1, Math.floor((rowHeight - 8) / 22))

    // "09:00 Reunião" ou só o assunto, no dia inteiro.
    function summaryLine(o) {
        const title = o.summary || "(sem assunto)"
        return o.all_day ? title : Dates.time(Dates.parse(o.start)) + "  " + title
    }

    DragHandler {
        id: swipe
        target: null
        xAxis.enabled: false
        onActiveChanged: {
            if (active || Math.abs(translation.y) < 60) return
            view.weekRequested(Dates.addDays(view.selected, translation.y < 0 ? 7 : -7))
        }
    }

    Label {
        id: rangeLabel
        x: Theme.pageMargin
        width: parent.width - Theme.pageMargin * 2
        text: Dates.weekRange(view.first)
        textStyle: "mediumLarge"
        elide: Text.ElideRight
        wrapMode: Text.NoWrap
    }

    Column {
        id: days
        anchors { top: rangeLabel.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right; bottom: parent.bottom }
        anchors.leftMargin: Theme.pageMargin
        anchors.rightMargin: Theme.pageMargin
        spacing: 2

        Repeater {
            model: 7
            delegate: Tilt {
                id: row
                required property int index
                readonly property var day: Dates.addDays(view.first, index)
                readonly property bool isToday: Dates.isSameDay(day, view.today)
                readonly property var dayItems: view.items.filter(o => Dates.occursOn(o, day))
                readonly property int hidden: Math.max(0, dayItems.length - view.linesPerRow)

                width: days.width
                height: view.rowHeight
                onClicked: view.dayClicked(day)

                Rectangle { anchors.fill: parent; color: Theme.chrome }

                // Dia da semana e número; hoje na cor de destaque.
                Rectangle {
                    id: dayBox
                    width: 64
                    height: parent.height
                    color: row.isToday ? Theme.accent : "transparent"
                    Text {
                        x: 8
                        y: 4
                        text: Dates.weekdaysShort[row.day.getDay()]
                        color: row.isToday ? "#ffffff" : Theme.subtle
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontSmall
                    }
                    Text {
                        x: 8
                        anchors.bottom: parent.bottom
                        anchors.bottomMargin: 2
                        text: row.day.getDate()
                        color: row.isToday ? "#ffffff" : Theme.foreground
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontLarge
                        font.weight: Font.Light
                    }
                }

                Column {
                    anchors { left: dayBox.right; leftMargin: Theme.margin; right: parent.right; rightMargin: 6; top: parent.top; topMargin: 4 }
                    Repeater {
                        model: row.dayItems.slice(0, row.hidden > 0 ? view.linesPerRow - 1 : view.linesPerRow)
                        delegate: Text {
                            required property var modelData
                            width: parent.width
                            text: view.summaryLine(modelData)
                            elide: Text.ElideRight
                            color: Theme.foreground
                            font.family: Theme.fontFamily
                            font.pixelSize: Theme.fontSmall
                        }
                    }
                    Text {
                        visible: row.hidden > 0
                        // A linha que sobra também mostra quantos não couberam.
                        text: "mais " + (row.hidden + 1)
                        color: Theme.accent
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontSmall
                    }
                }
            }
        }
    }
}
