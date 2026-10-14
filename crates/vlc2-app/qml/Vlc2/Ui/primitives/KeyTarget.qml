import QtQuick
import Vlc2.Ui

// Makes its parent reachable with Tab: Return, Enter or Space activate it, and
// the focus ring of D-012 (Accent/Main, outside the control) shows while it has
// focus. Clicks do not give focus, so the ring only appears from the keyboard.
Item {
    id: root

    property real radius: 6

    signal activated()

    anchors.fill: parent
    activeFocusOnTab: true
    Keys.onReturnPressed: root.activated()
    Keys.onEnterPressed: root.activated()
    Keys.onSpacePressed: root.activated()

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
