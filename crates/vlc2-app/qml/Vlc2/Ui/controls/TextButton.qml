import QtQuick
import QtQuick.Controls.Basic
import Vlc2.Ui

// Dialog footer buttons as drawn in the Figma dialogs (e.g. 6216:13614):
// a neutral one and the accent one for the main action, which Figma greys out
// (luminosity blend at 50 %) while disabled.
AbstractButton {
    id: control

    property bool primary: false

    implicitWidth: 100
    implicitHeight: 32
    padding: 0
    opacity: enabled ? 1 : 0.5
    hoverEnabled: true
    focusPolicy: Qt.TabFocus
    // Return and Enter click it too; with focus it keeps them and Space from the player's shortcuts.
    Keys.onShortcutOverride: event => event.accepted = [Qt.Key_Return, Qt.Key_Enter, Qt.Key_Space].includes(event.key)
    Keys.onReturnPressed: control.clicked()
    Keys.onEnterPressed: control.clicked()

    background: RoundRect {
        radius: 6
        color: !control.primary ? (control.pressed ? Theme.pressBack : control.hovered ? Theme.hoverBack : Theme.bgA3)
            : !control.enabled ? Theme.luminosity(Theme.bgAccentBright)
            : control.pressed ? Qt.darker(Theme.bgAccentBright, 1.2)
            : control.hovered ? Qt.lighter(Theme.bgAccentBright, 1.25) : Theme.bgAccentBright
        scale: control.pressed ? 0.97 : 1
        borderWidth: control.visualFocus ? 1 : 0
        borderColor: Theme.accentMain

        Behavior on color { ColorAnimation { duration: Theme.motionFast } }
        Behavior on scale { NumberAnimation { duration: Theme.motionFast; easing.type: Easing.OutCubic } }
    }

    contentItem: Item {
        UiText {
            x: (parent.width - width) / 2
            y: (parent.height - height) / 2
            text: control.text
            color: !control.primary ? Theme.fgA2 : control.enabled ? Theme.accentMain : Theme.luminosity(Theme.accentMain)
            font.pixelSize: 14
            font.weight: Font.DemiBold
        }
    }
}
