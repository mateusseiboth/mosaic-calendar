import QtQuick
import Mosaic.Controls
import Mosaic.Calendar

// Visão "ano": os doze meses pequenos. Tocar num mês abre a visão mês;
// deslizar para cima ou para baixo troca o ano.
Item {
    id: view

    property var calendar
    property var selected: Dates.startOfDay(new Date())
    property var today: Dates.startOfDay(new Date())

    signal yearRequested(var day)
    signal monthClicked(var day)

    readonly property int year: selected.getFullYear()
    readonly property var busy: {
        if (!calendar || calendar.revision < 0) return ({})
        const list = JSON.parse(calendar.busyDays(year + "-01-01", year + "-12-31"))
        const map = {}
        list.forEach(key => map[key] = true)
        return map
    }
    readonly property real gap: 16
    readonly property real monthWidth: (months.width - 2 * gap) / 3
    readonly property real monthHeight: (months.height - 3 * gap) / 4

    DragHandler {
        id: swipe
        target: null
        xAxis.enabled: false
        onActiveChanged: {
            if (active || Math.abs(translation.y) < 60) return
            view.yearRequested(Dates.addMonths(view.selected, translation.y < 0 ? 12 : -12))
        }
    }

    Label {
        id: yearLabel
        x: Theme.pageMargin
        text: view.year
        textStyle: "mediumLarge"
        color: view.year === view.today.getFullYear() ? Theme.accent : Theme.foreground
    }

    Grid {
        id: months
        anchors {
            top: yearLabel.bottom; topMargin: Theme.margin
            left: parent.left; leftMargin: Theme.pageMargin
            right: parent.right; rightMargin: Theme.pageMargin
            bottom: parent.bottom; bottomMargin: Theme.margin
        }
        columns: 3
        columnSpacing: view.gap
        rowSpacing: view.gap

        Repeater {
            model: 12
            delegate: MiniMonth {
                required property int index
                width: view.monthWidth
                height: view.monthHeight
                year: view.year
                month: index
                today: view.today
                busy: view.busy
                onClicked: view.monthClicked(new Date(view.year, index, 1))
            }
        }
    }
}
