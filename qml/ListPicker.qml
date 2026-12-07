import QtQuick
import Mosaic.Controls

// Lista de opções em tela cheia, no estilo do ListPicker do Windows Phone:
// título pequeno em maiúsculas, opções grandes em minúsculas, a atual na cor
// de destaque. As opções entram girando como uma catraca. Voltar fecha.
// (Mesmo desenho do ListPicker do mosaic-greeter.)
Rectangle {
    id: picker

    property bool open: false
    property string title
    property var model: []          // textos
    property int currentIndex: 0

    signal picked(int index)

    function show() {
        open = true
        list.positionViewAtIndex(currentIndex, ListView.Contain)
        forceActiveFocus()
    }
    function hide() {
        open = false
        if (parent) parent.forceActiveFocus()
    }

    anchors.fill: parent
    z: 50
    color: Theme.background
    visible: opacity > 0
    opacity: open ? 1 : 0
    Behavior on opacity { NumberAnimation { duration: Theme.durationFast } }

    Keys.onBackPressed: (e) => { hide(); e.accepted = true }
    Keys.onEscapePressed: (e) => { hide(); e.accepted = true }

    // Engole os toques para não chegarem à página de baixo.
    MouseArea { anchors.fill: parent }

    Text {
        id: header
        x: Theme.pageMargin
        y: Theme.pageMargin * 2
        text: picker.title
        color: Theme.subtle
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontSmall
        font.weight: Font.DemiBold
        font.capitalization: Font.AllUppercase
    }

    ListView {
        id: list
        anchors { top: header.bottom; topMargin: Theme.pageMargin; left: parent.left; right: parent.right; bottom: parent.bottom }
        model: picker.model
        clip: true

        delegate: Item {
            id: row
            required property string modelData
            required property int index

            width: ListView.view.width
            height: 64

            transform: Rotation {
                origin.x: 0
                origin.y: row.height / 2
                axis { x: 0; y: 1; z: 0 }
                angle: picker.open ? 0 : -80
                Behavior on angle {
                    SequentialAnimation {
                        PauseAnimation { duration: row.index * 35 }
                        NumberAnimation { duration: 260; easing.type: Easing.OutQuart }
                    }
                }
            }

            Text {
                x: Theme.pageMargin
                anchors.verticalCenter: parent.verticalCenter
                text: row.modelData.toLowerCase()
                color: row.index === picker.currentIndex ? Theme.accent : Theme.foreground
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontLarge
                font.weight: Font.Light
                scale: tap.pressed ? 0.96 : 1
                transformOrigin: Item.Left
            }

            MouseArea {
                id: tap
                anchors.fill: parent
                onClicked: {
                    picker.picked(row.index)
                    picker.hide()
                }
            }
        }
    }
}
