import QtQuick
import QtQuick.Controls.Basic
import Vlc2.Ui

// Figma "Icon Wrapper" (177:98): a 24 px icon centred in a padded hit area.
// Hover/pressed/focus follow D-012 and D-030 (docs/design/STATES.md); the
// accessible name doubles as the tooltip.
AbstractButton {
    id: control

    required property string iconName
    property color iconColor: iconGlyph.figmaColor
    property real radius: 4
    property string tip: Accessible.name

    implicitWidth: 30
    implicitHeight: 32
    padding: 0
    hoverEnabled: true
    focusPolicy: Qt.TabFocus
    // Return and Enter click it too; with focus it keeps them and Space from the player's shortcuts.
    Keys.onShortcutOverride: event => event.accepted = [Qt.Key_Return, Qt.Key_Enter, Qt.Key_Space].includes(event.key)
    Keys.onReturnPressed: control.clicked()
    Keys.onEnterPressed: control.clicked()

    background: RoundRect {
        radius: control.radius
        color: control.pressed ? Theme.pressBack : control.hovered ? Theme.hoverBack : Qt.alpha(Theme.hoverBack, 0)
        borderWidth: control.visualFocus ? 1 : 0
        borderColor: Theme.accentMain

        Behavior on color { ColorAnimation { duration: Theme.motionFast } }
    }

    contentItem: Item {
        Icon {
            id: iconGlyph

            x: (parent.width - width) / 2
            y: (parent.height - height) / 2
            name: control.iconName
            color: control.hovered && control.enabled ? Theme.lift(control.iconColor) : control.iconColor
            scale: control.pressed ? Theme.pressScale : 1

            Behavior on color { ColorAnimation { duration: Theme.motionFast } }
            Behavior on scale { NumberAnimation { duration: Theme.motionFast; easing.type: Easing.OutCubic } }
        }
    }

    HoverTip {
        text: control.tip
        suppressed: control.pressed
    }
}
