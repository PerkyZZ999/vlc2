import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Effects
import Vlc2.Ui

// A Figma menu as a popup: an `OptionList` over the "bg blur + shadow" effect,
// kept inside the window and scrolled when it is taller.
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

    // Top of row `index` inside the menu.
    function rowTop(index) {
        return list.tops[index]
    }

    parent: Overlay.overlay
    // Figma's menus are 265 px wide, the app menu 375.
    property real menuWidth: 265
    property alias inset: list.inset
    property alias radius: list.radius

    width: menuWidth
    height: Math.min(list.implicitHeight, parent.height - 2 * margin)
    padding: 0
    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
    transformOrigin: Popup.Top
    enter: PopupEnter {}
    exit: PopupExit {}

    // Figma "bg blur + shadow": the window's content under the menu, blurred.
    background: Backdrop {
        radius: root.radius
        shadow: true
        source: ApplicationWindow.contentItem
        origin: Qt.point(root.x, root.y)
    }

    // Down or up from the opened menu focuses its first or last row.
    focus: true
    contentItem: Flickable {
        focus: true
        clip: true
        contentHeight: list.implicitHeight
        boundsBehavior: Flickable.StopAtBounds
        Keys.onShortcutOverride: event => event.accepted = [Qt.Key_Up, Qt.Key_Down].includes(event.key)
        Keys.onDownPressed: list.focusRow(-1, 1)
        Keys.onUpPressed: list.focusRow(list.options.length, -1)

        OptionList {
            id: list

            width: root.menuWidth

            onChosen: index => {
                root.close()
                root.chosen(index)
            }
        }
    }
}
