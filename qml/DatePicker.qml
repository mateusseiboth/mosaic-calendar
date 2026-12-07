import QtQuick
import Mosaic.Controls

// Seletor de data em tela cheia, no estilo do DatePicker do Windows Phone:
// três colunas que rodam em loop (dia, mês, ano, na ordem do pt-BR) e a
// AppBar com "concluído" e "cancelar". Voltar também cancela.
//
//   DatePicker { id: picker; anchors.fill: parent; onAccepted: (date) => ... }
//   picker.show(new Date())
//
// Depende só de Mosaic.Controls e de PickerColumn (vão juntos para lá).
Rectangle {
    id: picker

    property string title: "escolha a data"
    property int minimumYear: 1900
    property int maximumYear: 2100
    property var weekdayNames: ["dom", "seg", "ter", "qua", "qui", "sex", "sáb"]
    property var monthNames: ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho",
                              "agosto", "setembro", "outubro", "novembro", "dezembro"]
    property bool open: false

    signal accepted(var date)
    signal canceled()

    readonly property int year: minimumYear + yearColumn.value
    readonly property int month: monthColumn.value          // 0 = janeiro
    readonly property int dayCount: new Date(year, month + 1, 0).getDate()
    readonly property var value: new Date(year, month, Math.min(dayColumn.value + 1, dayCount))

    function pad(n) { return n < 10 ? "0" + n : "" + n }

    function show(date) {
        const d = date || new Date()
        const y = Math.max(minimumYear, Math.min(maximumYear, d.getFullYear()))
        yearColumn.setValue(y - minimumYear, false)
        monthColumn.setValue(d.getMonth(), false)
        dayColumn.setValue(d.getDate() - 1, false)
        open = true
        forceActiveFocus()
    }
    // O foco volta para a página (e não para uma caixa de texto, que
    // reabriria o teclado): o "voltar" segue com a PageStack.
    function close() {
        open = false
        if (parent) parent.forceActiveFocus()
    }
    function accept() {
        close()
        accepted(value)
    }
    function cancel() {
        close()
        canceled()
    }

    anchors.fill: parent
    z: 50
    color: Theme.background
    visible: opacity > 0
    opacity: open ? 1 : 0
    Behavior on opacity { NumberAnimation { duration: Theme.durationFast } }

    Keys.onBackPressed: (e) => { cancel(); e.accepted = true }
    Keys.onEscapePressed: (e) => { cancel(); e.accepted = true }

    // Engole os toques para não chegarem à página de baixo.
    MouseArea { anchors.fill: parent }

    Text {
        id: header
        x: Theme.pageMargin
        y: Theme.pageMargin
        text: picker.title
        color: Theme.subtle
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontSmall
        font.weight: Font.DemiBold
        font.capitalization: Font.AllUppercase
    }

    Row {
        id: columns
        anchors { top: header.bottom; topMargin: Theme.margin; bottom: bar.top; left: parent.left; leftMargin: Theme.pageMargin }
        spacing: Theme.margin
        readonly property real cell: (picker.width - Theme.pageMargin * 2 - spacing * 2) / 3

        // Desce de cima ao abrir, como no telefone.
        transform: Translate {
            y: picker.open ? 0 : -40
            Behavior on y { NumberAnimation { duration: Theme.durationNormal; easing.type: Easing.OutCubic } }
        }

        PickerColumn {
            id: dayColumn
            width: columns.cell
            height: columns.height
            count: picker.dayCount
            primaryText: function(i) { return picker.pad(i + 1) }
            secondaryText: function(i) { return picker.weekdayNames[new Date(picker.year, picker.month, i + 1).getDay()] }
        }
        PickerColumn {
            id: monthColumn
            width: columns.cell
            height: columns.height
            count: 12
            primaryText: function(i) { return picker.pad(i + 1) }
            secondaryText: function(i) { return picker.monthNames[i] }
        }
        PickerColumn {
            id: yearColumn
            width: columns.cell
            height: columns.height
            count: picker.maximumYear - picker.minimumYear + 1
            primaryText: function(i) { return "" + (picker.minimumYear + i) }
        }
    }

    AppBar {
        id: bar
        buttons: [
            AppBarButton { icon: "checkmark"; text: "concluído"; onClicked: picker.accept() },
            AppBarButton { icon: "dismiss"; text: "cancelar"; onClicked: picker.cancel() }
        ]
    }
}
