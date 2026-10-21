pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import Vlc2.Ui

// A short text by its parent while the pointer rests on it: the name of an
// icon-only button, or the help of a settings row. Figma draws neither; the
// box takes the menus' tokens (D-028, D-030). Below the parent, or above it
// where the window ends.
Item {
    id: root

    property string text
    // Centred under the parent, or starting at its left edge.
    property bool centered: true
    property int delay: Theme.tipDelay
    // While true (e.g. the parent is pressed) the tip stays away; once pressed,
    // it stays away until the pointer leaves.
    property bool suppressed: false
    property bool dismissed: false

    anchors.fill: parent

    HoverHandler {
        id: hover

        enabled: root.text !== ""
        onHoveredChanged: {
            root.dismissed = false
            if (hovered)
                timer.restart()
            else
                tip.active = false
        }
    }
    Timer {
        id: timer

        interval: root.delay
        onTriggered: tip.active = hover.hovered && !root.suppressed && !root.dismissed
    }
    onSuppressedChanged: {
        if (suppressed) {
            dismissed = true
            tip.active = false
        }
    }

    Loader {
        id: tip

        active: false
        sourceComponent: Popup {
            readonly property real below: root.height + 6
            readonly property bool fitsBelow: root.mapToItem(null, 0, below + height).y <= root.Window.height - 4

            parent: root
            visible: true
            x: root.centered ? (root.width - width) / 2 : -8
            y: fitsBelow ? below : -height - 6
            width: Math.min(label.implicitWidth, 280) + 24
            margins: 4
            padding: 0
            closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
            onClosed: tip.active = false

            enter: Transition {
                NumberAnimation { property: "opacity"; from: 0; to: 1; duration: Theme.motionFast; easing.type: Easing.OutCubic }
            }

            background: RoundRect {
                radius: 6
                color: Theme.bgB2
                borderWidth: 1
                borderColor: Theme.bgA4
            }
            contentItem: Item {
                implicitHeight: label.implicitHeight + 16

                UiText {
                    id: label

                    x: 12
                    y: 8
                    width: Math.min(implicitWidth, 280)
                    text: root.text
                    color: Theme.fgA2
                    wrap: true
                    lineHeight: 18
                    font.pixelSize: 13
                }
            }
        }
    }
}
