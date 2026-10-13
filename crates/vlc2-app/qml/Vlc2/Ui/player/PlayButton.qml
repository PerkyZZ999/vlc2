import QtQuick
import QtQuick.Controls.Basic
import Vlc2.Ui

// Figma component "play" (848:1712): accent pill showing the action a click performs.
AbstractButton {
    id: control

    property bool playing: false

    implicitWidth: 54
    implicitHeight: 28
    padding: 0
    focusPolicy: Qt.TabFocus

    background: RoundRect {
        radius: 6
        color: control.pressed ? Theme.accentDim : Theme.accentButton

        RoundRect {
            x: -2
            y: -2
            width: parent.width + 4
            height: parent.height + 4
            radius: 8
            borderWidth: 1
            borderColor: Theme.accentMain
            visible: control.visualFocus
        }
    }

    contentItem: Item {
        Icon {
            x: 16
            y: 2
            name: control.playing ? "pause" : "play"
            color: Theme.fgB1
        }
    }
}
