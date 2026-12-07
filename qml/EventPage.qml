import QtQuick
import Mosaic.Controls
import Mosaic.Calendar

// Detalhe do compromisso: assunto grande, quando, onde, lembrete, repetição
// e observações. A AppBar edita ou exclui (num compromisso que se repete,
// exclui a série inteira).
Page {
    id: page

    property var calendar
    property string uid
    // Início da ocorrência tocada ("AAAA-MM-DDTHH:MM"); numa série, o dia
    // mostrado é o dela, não o da primeira.
    property string occurrenceStart

    readonly property var event: calendar && calendar.revision >= 0 ? JSON.parse(calendar.findEvent(uid)) : ({})
    readonly property bool exists: event.uid !== undefined
    readonly property bool repeats: (event.repeat || "").length > 0

    // Na série, o dia da ocorrência com a hora atual do compromisso.
    readonly property var start: {
        if (!exists) return new Date()
        const own = Dates.parse(event.start)
        if (!repeats || !occurrenceStart) return own
        const day = Dates.parse(occurrenceStart)
        return new Date(day.getFullYear(), day.getMonth(), day.getDate(), own.getHours(), own.getMinutes())
    }

    function whenText() {
        if (!exists) return ""
        if (event.all_day) return allDayText()
        const end = Dates.addMinutes(start, event.duration)
        if (Dates.isSameDay(start, end) || event.duration === 0)
            return Dates.longDateWithYear(start) + "\n" + Dates.time(start) + " às " + Dates.time(end)
        return Dates.longDateWithYear(start) + ", " + Dates.time(start) + " até\n"
               + Dates.longDateWithYear(end) + ", " + Dates.time(end)
    }
    function allDayText() {
        const days = Math.max(1, Math.round(event.duration / 1440))
        if (days === 1) return Dates.longDateWithYear(start) + "\ndia inteiro"
        return Dates.longDateWithYear(start) + " até\n" + Dates.longDateWithYear(Dates.addDays(start, days - 1))
    }
    function reminderText() {
        if (event.reminder < 0) return "nenhum"
        if (event.reminder === 0) return "na hora"
        return Dates.reminderLabel(event.reminder) + " antes"
    }

    function edit() {
        page.stack.push(Qt.resolvedUrl("EditPage.qml"), { calendar: page.calendar, uid: page.uid })
    }
    function remove() {
        page.calendar.deleteEvent(page.uid)
        page.stack.pop()
    }

    Rectangle { anchors.fill: parent; color: Theme.background }

    Label { id: title; x: Theme.pageMargin; y: Theme.margin; text: "Calendário"; textStyle: "title" }

    Flickable {
        anchors { top: title.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right; bottom: bar.top }
        contentHeight: details.height + Theme.pageMargin
        clip: true

        Column {
            id: details
            x: Theme.pageMargin
            width: parent.width - Theme.pageMargin * 2
            spacing: Theme.margin * 1.5

            Label {
                width: parent.width
                text: page.event.summary || "(sem assunto)"
                textStyle: "extraLarge"
            }
            Column {
                width: parent.width
                Label { text: "Quando"; textStyle: "subtle" }
                Label { width: parent.width; text: page.whenText(); textStyle: "mediumLarge" }
            }
            Column {
                width: parent.width
                visible: (page.event.location || "").length > 0
                Label { text: "Onde"; textStyle: "subtle" }
                Label { width: parent.width; text: page.event.location || ""; textStyle: "mediumLarge" }
            }
            Column {
                width: parent.width
                Label { text: "Lembrete"; textStyle: "subtle" }
                Label { width: parent.width; text: page.reminderText(); textStyle: "mediumLarge" }
            }
            Column {
                width: parent.width
                visible: page.repeats
                Label { text: "Repetir"; textStyle: "subtle" }
                Label { width: parent.width; text: Dates.repeatLabel(page.event.repeat); textStyle: "mediumLarge" }
            }
            Column {
                width: parent.width
                visible: (page.event.description || "").length > 0
                Label { text: "Observações"; textStyle: "subtle" }
                Label { width: parent.width; text: page.event.description || "" }
            }
        }
    }

    AppBar {
        id: bar
        buttons: [
            AppBarButton { icon: "edit"; text: "editar"; enabled: page.exists; onClicked: page.edit() },
            AppBarButton { icon: "delete"; text: "excluir"; enabled: page.exists; onClicked: confirm.show() }
        ]
    }

    MessageBox {
        id: confirm
        title: "Excluir compromisso?"
        message: page.repeats ? "Todas as repetições também serão excluídas." : ""
        buttons: ["excluir", "cancelar"]
        onClosed: (i) => { if (i === 0) page.remove() }
    }
}
