import QtQuick
import Vlc2.Ui

// Makes its parent reachable with Tab: Return, Enter or Space activate it, the
// arrow keys report `stepped` (-1 left / down, +1 right / up) for sliders, and
// the focus ring of D-012 (Accent/Main, outside the control) shows while it has
// focus. Clicks do not give focus, so the ring only appears from the keyboard.
Item {
    id: root

    property real radius: 6
    // Takes the arrow keys (for sliders) even where they are application shortcuts.
    property bool stepping: false

    signal activated()
    signal stepped(int direction)

    anchors.fill: parent
    activeFocusOnTab: true
    Keys.onReturnPressed: root.activated()
    Keys.onEnterPressed: root.activated()
    Keys.onSpacePressed: root.activated()
    // Space and the arrows are also player shortcuts; a focused control keeps them.
    Keys.onShortcutOverride: event => event.accepted = [Qt.Key_Return, Qt.Key_Enter, Qt.Key_Space].includes(event.key)
        || root.stepping && [Qt.Key_Left, Qt.Key_Right, Qt.Key_Up, Qt.Key_Down].includes(event.key)
    Keys.onLeftPressed: root.stepped(-1)
    Keys.onDownPressed: root.stepped(-1)
    Keys.onRightPressed: root.stepped(1)
    Keys.onUpPressed: root.stepped(1)

    RoundRect {
        x: -2
        y: -2
        width: root.width + 4
        height: root.height + 4
        radius: root.radius + 2
        borderWidth: 1
        borderColor: Theme.accentMain
        visible: root.activeFocus
    }
}
