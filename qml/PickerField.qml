import QtQuick
import Mosaic.Controls

// Campo de formulário que abre um seletor (data, hora, lista): cabeçalho
// pequeno e uma caixa com o valor atual, no visual da caixa de texto.
Item {
    id: field

    property string header
    property string text

    signal clicked()

    implicitWidth: 300
    implicitHeight: (header ? headerLabel.height + 4 : 0) + 48

    Label {
        id: headerLabel
        text: field.header
        textStyle: "subtle"
        visible: field.header.length > 0
    }

    Tilt {
        y: field.header ? headerLabel.height + 4 : 0
        width: parent.width
        height: 48
        onClicked: field.clicked()

        Rectangle {
            anchors.fill: parent
            color: Theme.textBox
            Text {
                anchors { left: parent.left; right: parent.right; margins: 10; verticalCenter: parent.verticalCenter }
                text: field.text
                elide: Text.ElideRight
                color: Theme.textBoxText
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontMedium
            }
        }
    }
}
