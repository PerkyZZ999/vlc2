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
    hoverEnabled: true
    focusPolicy: Qt.TabFocus

    background: RoundRect {
        radius: 6
        color: control.pressed ? Theme.accentDim : control.hovered ? Qt.lighter(Theme.accentButton, 1.12) : Theme.accentButton
        scale: control.pressed ? 0.96 : 1

        Behavior on color { ColorAnimation { duration: Theme.motionFast } }
        Behavior on scale { NumberAnimation { duration: Theme.motionFast; easing.type: Easing.OutCubic } }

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
            scale: control.pressed ? Theme.pressScale : 1

            Behavior on scale { NumberAnimation { duration: Theme.motionFast; easing.type: Easing.OutCubic } }
        }
    }

    HoverTip {
        text: control.Accessible.name
        suppressed: control.pressed
    }
}
