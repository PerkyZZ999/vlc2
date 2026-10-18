import QtQuick
import QtQuick.Controls.Basic
import Vlc2.Ui

// Figma component "Toggle" (536:1014): variants ON 536:1013, OFF 536:1336.
// Rest state is pixel-matched; hover/pressed/focus/motion follow D-012 and D-030.
AbstractButton {
    id: control

    checkable: true
    checked: true
    implicitWidth: 68
    implicitHeight: 32
    padding: 0
    hoverEnabled: true
    focusPolicy: Qt.StrongFocus
    // With focus it keeps Space (play / pause elsewhere) for itself.
    Keys.onShortcutOverride: event => event.accepted = event.key === Qt.Key_Space

    background: RoundRect {
        radius: 6
        color: control.hovered && control.enabled ? Theme.bgA5 : Theme.bgB2

        Behavior on color { ColorAnimation { duration: Theme.motionFast } }

        // Keyboard focus ring, drawn outside the control.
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
        // Label well: Accent/Bright on the left when on, BG/A4 on the right when off.
        RoundRect {
            x: control.checked ? 3 : 32
            y: 3
            width: 33
            height: 26
            radius: 3
            color: control.checked ? Theme.bgAccentBright : Theme.bgA4
            Behavior on x { NumberAnimation { duration: Theme.motionNormal; easing.type: Easing.OutCubic } }
            Behavior on color { ColorAnimation { duration: Theme.motionNormal } }
        }

        // Knob.
        RoundRect {
            x: control.checked ? 39 : 3
            y: 3
            width: 26
            height: 26
            radius: 3
            color: {
                const base = control.checked ? Theme.accentDim : Theme.fgA4
                return control.pressed ? Qt.darker(base, 1.2) : base
            }
            Behavior on x { NumberAnimation { duration: Theme.motionNormal; easing.type: Easing.OutCubic } }
            Behavior on color { ColorAnimation { duration: Theme.motionFast } }
        }

        UiText {
            x: control.checked ? 10 : 36
            y: 9
            text: control.checked ? qsTr("ON") : qsTr("OFF")
            color: control.checked ? Theme.accentMain : Theme.fgA3
            font.pixelSize: 12
        }
    }
}
