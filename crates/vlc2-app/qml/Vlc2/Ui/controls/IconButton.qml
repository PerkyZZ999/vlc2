import QtQuick
import QtQuick.Controls.Basic
import Vlc2.Ui

// Figma "Icon Wrapper" (177:98): a 24 px icon centred in a padded hit area.
// Hover/pressed/focus follow D-012 (docs/design/STATES.md).
AbstractButton {
    id: control

    required property string iconName
    property color iconColor: icon.figmaColor
    property real radius: 4

    implicitWidth: 30
    implicitHeight: 32
    padding: 0
    focusPolicy: Qt.TabFocus
    // Return and Enter click it too; with focus it keeps them and Space from the player's shortcuts.
    Keys.onShortcutOverride: event => event.accepted = [Qt.Key_Return, Qt.Key_Enter, Qt.Key_Space].includes(event.key)
    Keys.onReturnPressed: control.clicked()
    Keys.onEnterPressed: control.clicked()

    background: RoundRect {
        radius: control.radius
        color: control.pressed ? Theme.bgA1 : control.hovered ? Theme.bgA4 : "transparent"
        borderWidth: control.visualFocus ? 1 : 0
        borderColor: Theme.accentMain
    }

    contentItem: Item {
        Icon {
            id: icon

            x: (parent.width - width) / 2
            y: (parent.height - height) / 2
            name: control.iconName
            color: control.iconColor
        }
    }
}
