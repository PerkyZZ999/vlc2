import QtQuick
import Vlc2.Ui

// Makes its parent reachable with Tab: Return, Enter or Space activate it, the
// arrow keys report `stepped` (-1 left / down, +1 right / up; `vertical` for
// up / down) for sliders and menus, and the focus ring of D-012 (Accent/Main,
// outside the control) shows while it has focus. Clicks do not give focus, so
// the ring only appears from the keyboard.
Item {
    id: root

    property real radius: 6
    // Takes the arrow keys (for sliders and menus) even where they are application shortcuts.
    property bool stepping: false
    // In a list, up and down move the focus to the previous or next row (or control).
    property bool walking: false

    signal activated()
    signal stepped(int direction, bool vertical)

    anchors.fill: parent
    activeFocusOnTab: true
    Keys.onReturnPressed: root.activated()
    Keys.onEnterPressed: root.activated()
    Keys.onSpacePressed: root.activated()
    // Space and the arrows are also player shortcuts; a focused control keeps them.
    Keys.onShortcutOverride: event => event.accepted = [Qt.Key_Return, Qt.Key_Enter, Qt.Key_Space].includes(event.key)
        || root.stepping && [Qt.Key_Left, Qt.Key_Right, Qt.Key_Up, Qt.Key_Down].includes(event.key)
        || root.walking && [Qt.Key_Up, Qt.Key_Down].includes(event.key)
    Keys.onLeftPressed: root.stepped(-1, false)
    Keys.onDownPressed: root.walking ? root.nextItemInFocusChain(true).forceActiveFocus(Qt.TabFocusReason) : root.stepped(-1, true)
    Keys.onRightPressed: root.stepped(1, false)
    Keys.onUpPressed: root.walking ? root.nextItemInFocusChain(false).forceActiveFocus(Qt.BacktabFocusReason) : root.stepped(1, true)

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
