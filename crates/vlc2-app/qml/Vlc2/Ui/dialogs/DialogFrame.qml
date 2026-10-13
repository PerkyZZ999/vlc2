import QtQuick
import Vlc2.Ui

// Shell shared by the Figma dialogs (e.g. "Open network stream" 6216:13614):
// 50 px title bar with a close button over a rounded 95 % opaque body.
Item {
    id: root

    property string title
    default property alias content: body.data

    signal closeRequested()
    signal moveRequested()

    RoundRect {
        anchors.fill: parent
        radius: 14
        color: Theme.overlay(Theme.bgA4)
    }

    RoundRect {
        width: root.width
        height: 50
        topRadius: 14
        bottomRadius: 0
        color: Theme.bgB2

        DragHandler {
            target: null
            onActiveChanged: if (active) root.moveRequested()
        }

        UiText {
            x: 19
            y: 16.5
            text: root.title
            color: Theme.fgA2
            font.pixelSize: 14
        }

        IconButton {
            x: root.width - 41
            y: 9
            width: 32
            height: 32
            iconName: "close"
            Accessible.name: qsTr("Close")
            onClicked: root.closeRequested()
        }
    }

    Item {
        id: body

        y: 50
        width: root.width
        height: root.height - 50
    }
}
