import QtQuick
import Mosaic.Controls
import Mosaic.Calendar

// Um mês pequeno da visão "ano": o nome do mês e os números dos dias, com o
// dia de hoje na cor de destaque e os dias com compromisso em destaque.
Tilt {
    id: mini

    property int year
    property int month          // 0 = janeiro
    property var today: Dates.startOfDay(new Date())
    property var busy: ({})     // { "AAAA-MM-DD": true }

    readonly property var first: new Date(year, month, 1)
    readonly property int offset: first.getDay()
    readonly property int dayCount: Dates.daysInMonth(year, month)
    readonly property bool isCurrentMonth: today.getFullYear() === year && today.getMonth() === month
    readonly property real cell: width / 7

    Text {
        id: monthName
        text: Dates.months[mini.month]
        color: mini.isCurrentMonth ? Theme.accent : Theme.foreground
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontNormal
    }

    Grid {
        anchors.top: monthName.bottom
        anchors.topMargin: 4
        columns: 7
        Repeater {
            model: 42
            delegate: Item {
                id: slot
                required property int index
                readonly property int day: index - mini.offset + 1
                readonly property bool isDay: day >= 1 && day <= mini.dayCount
                readonly property string key: Dates.dayKey(new Date(mini.year, mini.month, Math.max(1, day)))
                readonly property bool isToday: isDay && mini.isCurrentMonth && mini.today.getDate() === day

                width: mini.cell
                height: mini.cell * 0.85

                Rectangle {
                    anchors.fill: parent
                    visible: slot.isToday
                    color: Theme.accent
                }
                Text {
                    anchors.centerIn: parent
                    visible: slot.isDay
                    text: slot.day
                    color: slot.isToday ? Theme.foreground : (mini.busy[slot.key] ? Theme.accent : Theme.subtle)
                    font.family: Theme.fontFamily
                    font.pixelSize: 10
                    font.weight: mini.busy[slot.key] ? Font.DemiBold : Font.Normal
                }
            }
        }
    }
}
