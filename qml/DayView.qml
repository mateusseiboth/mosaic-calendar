import QtQuick
import Mosaic.Controls
import Mosaic.Calendar

// Visão "dia": a data por extenso, os compromissos de dia inteiro e a grade
// de 24 horas com os compromissos como blocos na cor de destaque. Os que se
// sobrepõem ficam lado a lado. Deslizar para os lados troca o dia; tocar
// numa hora vazia cria um compromisso nela.
Item {
    id: view

    property var calendar
    property var day: Dates.startOfDay(new Date())
    property var now: new Date()

    signal dayRequested(var day)
    signal eventClicked(string uid, string start)
    signal slotClicked(var start)

    readonly property real hourHeight: 64.8      // 72 × 0.9
    readonly property real labelWidth: 64
    readonly property bool isToday: Dates.isSameDay(day, now)

    readonly property var items: {
        if (!calendar || calendar.revision < 0) return []
        const key = Dates.dayKey(day)
        return JSON.parse(calendar.occurrences(key, key))
    }
    readonly property var allDayItems: items.filter(o => isWholeDay(o))
    readonly property var blocks: layout(items.filter(o => !isWholeDay(o)))

    // Dia inteiro, ou um compromisso de horário que cobre o dia todo.
    function isWholeDay(o) {
        if (o.all_day) return true
        return Dates.parse(o.start) <= day && Dates.parse(o.end) >= Dates.addDays(day, 1)
    }

    // Posição em horas (0 a 24) dentro do dia e a coluna de cada bloco: os
    // que se sobrepõem dividem a largura.
    function layout(list) {
        const dayStart = day.getTime(), dayEnd = Dates.addDays(day, 1).getTime()
        const minimum = 30 * 60000
        const result = list.map(o => {
            const s = Math.max(Dates.parse(o.start).getTime(), dayStart)
            const e = Math.min(Math.max(Dates.parse(o.end).getTime(), s + minimum), dayEnd)
            return { item: o, top: (s - dayStart) / 3600000, bottom: (e - dayStart) / 3600000, column: 0, columns: 1 }
        }).sort((a, b) => a.top - b.top)
        let group = [], columnEnds = [], groupEnd = -1
        const closeGroup = () => {
            group.forEach(b => b.columns = columnEnds.length)
            group = []
            columnEnds = []
        }
        for (const b of result) {
            if (b.top >= groupEnd) closeGroup()
            const free = columnEnds.findIndex(end => end <= b.top)
            b.column = free >= 0 ? free : columnEnds.length
            columnEnds[b.column] = b.bottom
            group.push(b)
            groupEnd = Math.max(groupEnd, b.bottom)
        }
        closeGroup()
        return result
    }

    // Começa mostrando o primeiro compromisso (ou 8h, ou a hora atual hoje).
    function scrollToStart() {
        const first = blocks.length > 0 ? blocks[0].top : 8
        const hour = isToday ? Math.min(first, now.getHours()) : first
        hours.contentY = Math.max(0, Math.min(hour * hourHeight - hourHeight / 2,
                                              hours.contentHeight - hours.height))
    }
    onDayChanged: Qt.callLater(scrollToStart)
    Component.onCompleted: Qt.callLater(scrollToStart)

    // ---- Deslizar para os lados troca o dia. Pega o gesto antes do Pivot
    // (o Pivot ainda troca de visão pelo cabeçalho).
    DragHandler {
        id: swipe
        target: null
        yAxis.enabled: false
        grabPermissions: PointerHandler.CanTakeOverFromAnything | PointerHandler.ApprovesTakeOverByAnything
        onActiveChanged: {
            if (active) return
            const dx = translation.x
            if (Math.abs(dx) < view.width * 0.15) return
            view.dayRequested(Dates.addDays(view.day, dx < 0 ? 1 : -1))
        }
    }

    Item {
        id: content
        width: parent.width
        height: parent.height
        x: swipe.active ? swipe.translation.x * 0.5 : 0
        opacity: 1 - Math.min(0.6, Math.abs(x) / view.width)
        Behavior on x { enabled: !swipe.active; NumberAnimation { duration: Theme.durationNormal; easing.type: Easing.OutCubic } }

        Label {
            id: dateLabel
            x: Theme.pageMargin
            width: parent.width - Theme.pageMargin * 2
            text: Dates.longDateNear(view.day, view.now)
            textStyle: "mediumLarge"
            color: view.isToday ? Theme.accent : Theme.foreground
            elide: Text.ElideRight
            wrapMode: Text.NoWrap
        }

        Column {
            id: allDayColumn
            anchors { top: dateLabel.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right }
            anchors.leftMargin: Theme.pageMargin
            anchors.rightMargin: Theme.pageMargin
            spacing: 4
            Repeater {
                model: view.allDayItems
                delegate: Tilt {
                    id: allDayRow
                    required property var modelData
                    width: allDayColumn.width
                    height: 36
                    onClicked: view.eventClicked(modelData.uid, modelData.start)
                    Rectangle {
                        anchors.fill: parent
                        color: Theme.accent
                        Text {
                            anchors { left: parent.left; right: parent.right; margins: 8; verticalCenter: parent.verticalCenter }
                            text: allDayRow.modelData.summary || "(sem assunto)"
                            elide: Text.ElideRight
                            color: Theme.foreground
                            font.family: Theme.fontFamily
                            font.pixelSize: Theme.fontNormal
                        }
                    }
                }
            }
        }

        Flickable {
            id: hours
            anchors {
                top: allDayColumn.bottom
                topMargin: view.allDayItems.length > 0 ? Theme.margin : 0
                left: parent.left; right: parent.right; bottom: parent.bottom
            }
            clip: true
            flickableDirection: Flickable.VerticalFlick
            contentWidth: width
            contentHeight: 24 * view.hourHeight + Theme.margin

            // Linhas das horas; tocar numa hora vazia cria um compromisso.
            Repeater {
                model: 24
                delegate: Item {
                    id: slot
                    required property int index
                    y: index * view.hourHeight
                    width: hours.width
                    height: view.hourHeight

                    Rectangle {
                        x: view.labelWidth
                        width: parent.width - view.labelWidth - Theme.pageMargin
                        height: 1
                        color: Theme.chromeLight
                    }
                    Text {
                        x: Theme.pageMargin
                        y: 2
                        text: Dates.pad(slot.index) + ":00"
                        color: Theme.subtle
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontSmall
                    }
                    MouseArea {
                        anchors.fill: parent
                        anchors.leftMargin: view.labelWidth
                        onClicked: view.slotClicked(new Date(view.day.getFullYear(), view.day.getMonth(),
                                                             view.day.getDate(), slot.index, 0))
                    }
                }
            }

            // Os compromissos.
            Repeater {
                model: view.blocks
                delegate: Tilt {
                    id: block
                    required property var modelData
                    readonly property real lane: (hours.width - view.labelWidth - Theme.pageMargin) / modelData.columns
                    x: view.labelWidth + modelData.column * lane
                    y: modelData.top * view.hourHeight + 1
                    width: lane - 3
                    height: Math.max(22, (modelData.bottom - modelData.top) * view.hourHeight - 3)
                    onClicked: view.eventClicked(modelData.item.uid, modelData.item.start)

                    Rectangle {
                        anchors.fill: parent
                        color: Theme.accent
                        clip: true
                        Column {
                            x: 6
                            y: 3
                            width: parent.width - 12
                            Text {
                                width: parent.width
                                text: block.modelData.item.summary || "(sem assunto)"
                                elide: Text.ElideRight
                                color: Theme.foreground
                                font.family: Theme.fontFamily
                                font.pixelSize: Theme.fontNormal
                            }
                            Text {
                                width: parent.width
                                visible: block.modelData.item.location.length > 0 && block.height > 44
                                text: block.modelData.item.location
                                elide: Text.ElideRight
                                color: "#d9ffffff"
                                font.family: Theme.fontFamily
                                font.pixelSize: Theme.fontSmall
                            }
                        }
                    }
                }
            }

            // Hora atual.
            Rectangle {
                visible: view.isToday
                x: view.labelWidth - 6
                y: (view.now.getHours() + view.now.getMinutes() / 60) * view.hourHeight
                width: hours.width - view.labelWidth - Theme.pageMargin + 6
                height: 2
                color: Theme.foreground
                z: 2
            }
        }
    }
}
