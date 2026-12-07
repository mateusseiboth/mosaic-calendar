import QtQuick
import Mosaic.Controls

// Uma coluna dos seletores de data e hora no estilo do Windows Phone: uma
// fita vertical de quadrados que roda em loop, com o escolhido no meio, na
// cor de destaque. Rolando, a coluna inteira aparece; parada, os outros
// quadrados ficam apagados. Tocar num quadrado o escolhe.
//
// Uso: `count` itens, `primaryText(i)` (o número grande) e, se quiser,
// `secondaryText(i)` (o nome pequeno). `value` é o índice escolhido;
// `setValue(i)` muda por código.
//
// Depende só de Mosaic.Controls (vai para lá junto com DatePicker/TimePicker).
Item {
    id: column

    property int count: 0
    property int value: 0
    property var primaryText: function(i) { return "" + i }
    property var secondaryText: function(i) { return "" }
    property real cellSize: width
    property real spacing: 10.8
    // Destaca a coluna inteira (a que o usuário está mexendo).
    readonly property bool active: view.moving || view.dragging || view.flicking

    signal picked(int index)

    readonly property real step: cellSize + spacing
    // Ímpar, para haver um quadrado exatamente no meio.
    readonly property int visibleCells: Math.max(3, 2 * Math.ceil(height / step / 2) + 1)

    function setValue(i, animated) {
        const target = Math.max(0, Math.min(count - 1, i))
        value = target
        if (animated) view.currentIndex = target
        else view.positionViewAtIndex(target, PathView.SnapPosition)
    }

    // O mês mudou e o dia 31 deixou de existir: fica no último dia válido.
    onCountChanged: Qt.callLater(() => setValue(value, true))

    PathView {
        id: view
        anchors.fill: parent
        model: column.count
        clip: true
        pathItemCount: Math.min(column.visibleCells, column.count)
        preferredHighlightBegin: 0.5
        preferredHighlightEnd: 0.5
        highlightRangeMode: PathView.StrictlyEnforceRange
        snapMode: PathView.SnapToItem
        highlightMoveDuration: Theme.durationNormal
        dragMargin: width
        flickDeceleration: 900

        path: Path {
            startX: view.width / 2
            startY: view.height / 2 - column.step * view.pathItemCount / 2
            PathLine {
                x: view.width / 2
                y: view.height / 2 + column.step * view.pathItemCount / 2
            }
        }

        onMovementEnded: {
            column.value = currentIndex
            column.picked(currentIndex)
        }

        delegate: Item {
            id: cell
            required property int index
            readonly property bool isCurrent: PathView.isCurrentItem

            width: column.cellSize
            height: column.cellSize
            opacity: isCurrent || column.active ? 1 : 0.35
            Behavior on opacity { NumberAnimation { duration: Theme.durationFast } }

            Rectangle {
                anchors.fill: parent
                color: cell.isCurrent ? Theme.accent : "transparent"
                border.width: cell.isCurrent ? 0 : 2.7
                border.color: Theme.chromeLight
            }
            Text {
                x: 8
                y: 6
                text: column.secondaryText(cell.index)
                color: cell.isCurrent ? Theme.foreground : Theme.subtle
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontSmall
            }
            Text {
                x: 8
                anchors.bottom: parent.bottom
                anchors.bottomMargin: 2
                text: column.primaryText(cell.index)
                color: cell.isCurrent ? Theme.foreground : Theme.subtle
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontExtraLarge
                font.weight: Font.Light
            }
            MouseArea {
                anchors.fill: parent
                onClicked: {
                    column.setValue(cell.index, true)
                    column.picked(cell.index)
                }
            }
        }
    }
}
