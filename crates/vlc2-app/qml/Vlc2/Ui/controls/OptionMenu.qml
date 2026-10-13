import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Effects
import Vlc2.Ui

// A Figma menu as a popup: an `OptionList` with the "bg blur + shadow" drop
// shadow, kept inside the window and scrolled when it is taller.
Popup {
    id: root

    property alias options: list.options

    signal chosen(int index)

    // Opens with its top-left corner at `position` (window coordinates), moved to fit.
    function openAt(position) {
        const area = parent
        x = Math.max(margin, Math.min(position.x, area.width - width - margin))
        y = Math.max(margin, Math.min(position.y, area.height - height - margin))
        open()
    }

    readonly property real margin: 8

    parent: Overlay.overlay
    width: list.implicitWidth
    height: Math.min(list.implicitHeight, parent.height - 2 * margin)
    padding: 0
    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside

    background: RectangularShadow {
        radius: 10
        blur: Theme.shadowRadius
        offset.y: Theme.shadowOffsetY
        color: Theme.shadowColor
    }

    contentItem: Flickable {
        clip: true
        contentHeight: list.implicitHeight
        boundsBehavior: Flickable.StopAtBounds

        OptionList {
            id: list

            onChosen: index => {
                root.close()
                root.chosen(index)
            }
        }
    }
}
