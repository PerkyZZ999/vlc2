import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Effects
import Vlc2.Ui

// The open state of the Figma `Dropdown` (2372:8301): the options drop over
// the control in rows of its own height, the current one ticked.
Popup {
    id: root

    property var options: []
    property string current
    // Height of a row: the closed control's inner height.
    property real rowHeight: 32

    signal chosen(string option)

    height: Math.min(options.length * (rowHeight + 2) + 2, 8 * (rowHeight + 2) + 2)
    padding: 0
    // Keeps a list opened near the window's edge inside the window.
    margins: 8
    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside

    background: Item {
        RectangularShadow {
            anchors.fill: parent
            radius: 6
            blur: 13.8
            offset.y: 4
            color: Theme.dropdownShadow
        }
        RoundRect {
            anchors.fill: parent
            radius: 6
            color: Theme.bgA4
        }
    }

    contentItem: ListView {
        clip: true
        topMargin: 2
        bottomMargin: 2
        spacing: 2
        boundsBehavior: Flickable.StopAtBounds
        model: root.options

        delegate: RoundRect {
            id: row

            required property string modelData
            readonly property bool current: modelData === root.current

            x: 2
            width: ListView.view.width - 4
            height: root.rowHeight
            radius: 4
            color: current || rowHover.hovered ? Theme.optionBack : "transparent"

            UiText {
                x: 14
                y: (parent.height - height) / 2
                width: Math.min(implicitWidth, parent.width - 62)
                text: row.modelData
                color: Theme.fgA2
                elide: Text.ElideRight
                font.pixelSize: 14
            }
            Icon {
                x: parent.width - 38
                y: (parent.height - height) / 2
                visible: row.current
                name: "check-active"
            }
            HoverHandler { id: rowHover }
            TapHandler {
                onTapped: {
                    root.close()
                    root.chosen(row.modelData)
                }
            }
            Accessible.role: Accessible.MenuItem
            Accessible.name: row.modelData
        }
    }
}
