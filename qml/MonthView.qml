import QtQuick
import Mosaic.Controls
import Mosaic.Calendar

// Visão "mês": a grade do mês (seis semanas, domingo a sábado) com os
// números, uma marca nos dias com compromisso e o dia de hoje na cor de
// destaque. Tocar num dia abre a visão dia; deslizar para cima ou para baixo
// troca o mês.
Item {
    id: view

    property var calendar
    property var selected: Dates.startOfDay(new Date())
    property var today: Dates.startOfDay(new Date())

    signal monthRequested(var day)
    signal dayClicked(var day)

    readonly property var firstOfMonth: new Date(selected.getFullYear(), selected.getMonth(), 1)
    readonly property var gridStart: Dates.startOfWeek(firstOfMonth)
    // Dias com compromisso, como { "AAAA-MM-DD": true }.
    readonly property var busy: {
        if (!calendar || calendar.revision < 0) return ({})
        const list = JSON.parse(calendar.busyDays(Dates.dayKey(gridStart), Dates.dayKey(Dates.addDays(gridStart, 41))))
        const map = {}
        list.forEach(key => map[key] = true)
        return map
    }
    readonly property real cellWidth: (grid.width - 6 * grid.columnSpacing) / 7
    readonly property real cellHeight: (grid.height - 5 * grid.rowSpacing) / 6

    DragHandler {
        id: swipe
        target: null
        xAxis.enabled: false
        onActiveChanged: {
            if (active || Math.abs(translation.y) < 60) return
            view.monthRequested(Dates.addMonths(view.selected, translation.y < 0 ? 1 : -1))
        }
    }

    Label {
        id: monthLabel
        x: Theme.pageMargin
        text: Dates.monthYear(view.selected)
        textStyle: "mediumLarge"
    }

    Row {
        id: weekdayRow
        anchors { top: monthLabel.bottom; topMargin: Theme.margin; left: parent.left; leftMargin: Theme.pageMargin }
        spacing: grid.columnSpacing
        Repeater {
            model: Dates.weekdayInitials
            delegate: Text {
                required property string modelData
                width: view.cellWidth
                text: modelData
                color: Theme.subtle
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontSmall
            }
        }
    }

    Grid {
        id: grid
        anchors {
            top: weekdayRow.bottom; topMargin: 6
            left: parent.left; leftMargin: Theme.pageMargin
            right: parent.right; rightMargin: Theme.pageMargin
            bottom: parent.bottom; bottomMargin: Theme.margin
        }
        columns: 7
        columnSpacing: 4
        rowSpacing: 4

        Repeater {
            model: 42
            delegate: Tilt {
                id: cell
                required property int index
                readonly property var day: Dates.addDays(view.gridStart, index)
                readonly property bool inMonth: day.getMonth() === view.firstOfMonth.getMonth()
                readonly property bool isToday: Dates.isSameDay(day, view.today)
                readonly property bool isSelected: Dates.isSameDay(day, view.selected)
                readonly property bool isBusy: view.busy[Dates.dayKey(day)] === true

                width: view.cellWidth
                height: view.cellHeight
                onClicked: view.dayClicked(day)

                Rectangle {
                    anchors.fill: parent
                    color: cell.isToday ? Theme.accent : (cell.inMonth ? Theme.chrome : "transparent")
                    border.width: cell.isSelected && !cell.isToday ? 2 : 0
                    border.color: Theme.foreground
                }
                Text {
                    x: 6
                    y: 2
                    text: cell.day.getDate()
                    color: cell.isToday ? "#ffffff" : cell.inMonth ? Theme.foreground : Theme.disabled
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontNormal
                }
                // Marca de dia com compromisso.
                Rectangle {
                    visible: cell.isBusy
                    anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 6 }
                    height: 4
                    color: cell.isToday ? "#ffffff" : Theme.accent
                }
            }
        }
    }
}
