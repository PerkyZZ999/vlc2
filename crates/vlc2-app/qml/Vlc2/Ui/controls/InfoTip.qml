import QtQuick
import QtQuick.Controls.Basic
import Vlc2.Ui

// A short explanation under its parent (an info icon) while the pointer rests
// on it. Figma draws the icons only; the box takes the menus' tokens (D-028).
Item {
    id: root

    property string text

    anchors.fill: parent

    HoverHandler {
        id: hover

        enabled: root.text !== ""
        onHoveredChanged: hovered ? delay.restart() : tip.close()
    }
    Timer {
        id: delay

        interval: 400
        onTriggered: if (hover.hovered) tip.open()
    }

    Popup {
        id: tip

        x: -8
        y: root.height + 6
        width: Math.min(label.implicitWidth, 280) + 24
        padding: 0
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside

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
