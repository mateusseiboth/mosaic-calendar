import QtQuick
import Mosaic.Controls

// Seletor de hora em tela cheia, no estilo do TimePicker do Windows Phone:
// colunas de horas (0 a 23) e minutos (0 a 59) que rodam em loop, e a
// AppBar com "concluído" e "cancelar". Voltar também cancela.
//
//   TimePicker { id: picker; anchors.fill: parent; onAccepted: (hour, minute) => ... }
//   picker.show(14, 30)
//
// Depende só de Mosaic.Controls e de PickerColumn (vão juntos para lá).
Rectangle {
    id: picker

    property string title: "escolha a hora"
    // De quantos em quantos minutos a coluna de minutos anda (1 = todos).
    property int minuteStep: 1
    property bool open: false

    signal accepted(int hour, int minute)
    signal canceled()

    readonly property int hour: hourColumn.value
    readonly property int minute: minuteColumn.value * minuteStep

    function pad(n) { return n < 10 ? "0" + n : "" + n }

    function show(hour, minute) {
        hourColumn.setValue(hour, false)
        minuteColumn.setValue(Math.round(minute / minuteStep) % minuteColumn.count, false)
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
        accepted(hour, minute)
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
        // Mesma largura das colunas do seletor de data.
        readonly property real cell: (picker.width - Theme.pageMargin * 2 - spacing * 2) / 3

        transform: Translate {
            y: picker.open ? 0 : -40
            Behavior on y { NumberAnimation { duration: Theme.durationNormal; easing.type: Easing.OutCubic } }
        }

        PickerColumn {
            id: hourColumn
            width: columns.cell
            height: columns.height
            count: 24
            primaryText: function(i) { return picker.pad(i) }
        }
        PickerColumn {
            id: minuteColumn
            width: columns.cell
            height: columns.height
            count: Math.ceil(60 / Math.max(1, picker.minuteStep))
            primaryText: function(i) { return picker.pad(i * picker.minuteStep) }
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
