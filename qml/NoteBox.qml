import QtQuick
import Mosaic.Controls

// Caixa de texto de várias linhas (observações), no visual do TextBox:
// cinza parada, branca com borda na cor de destaque quando em foco.
FocusScope {
    id: box

    property alias text: edit.text
    property string header

    implicitWidth: 300
    implicitHeight: (header ? headerLabel.height + 4 : 0) + Math.max(96, edit.contentHeight + 20)

    Label {
        id: headerLabel
        text: box.header
        textStyle: "subtle"
        visible: box.header.length > 0
    }

    Rectangle {
        y: box.header ? headerLabel.height + 4 : 0
        width: parent.width
        height: box.height - y
        color: edit.activeFocus ? Theme.textBoxFocused : Theme.textBox
        border.color: edit.activeFocus ? Theme.accent : "transparent"
        border.width: 2.7

        TextEdit {
            id: edit
            anchors.fill: parent
            anchors.margins: 10
            wrapMode: TextEdit.Wrap
            color: Theme.textBoxText
            selectionColor: Theme.accent
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontMedium
            focus: true
        }
    }
}
