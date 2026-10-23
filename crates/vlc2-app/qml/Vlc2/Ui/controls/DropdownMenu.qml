pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Effects
import Vlc2.Ui

// The open state of the Figma `Dropdown` (2372:8301): the options drop over
// the control in rows of its own height, the current one ticked.
Popup {
    id: root

    property var options: []
    // An icon per option, by name ("" for none), drawn before its text (Audio Visualizer 2372:8639).
    property list<string> icons
    property string current
    // Height of a row: the closed control's inner height.
    property real rowHeight: 32

    signal chosen(string option)

    height: Math.min(options.length * (rowHeight + 2) + 2, 8 * (rowHeight + 2) + 2)
    padding: 0
    // Keeps a list opened near the window's edge inside the window.
    margins: 8
    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
    transformOrigin: Popup.Top
    enter: PopupEnter {}
    exit: PopupExit {}
    // The arrow keys walk the options (ringed, D-012) and Return chooses one.
    focus: true
    onOpened: choices.currentIndex = -1

    function choose(option) {
        close()
        chosen(option)
    }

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
        // Presses on the list never reach what lies under it.
        MouseArea { anchors.fill: parent }
    }

    contentItem: ListView {
        id: choices

        focus: true
        clip: true
        topMargin: 2
        bottomMargin: 2
        spacing: 2
        boundsBehavior: Flickable.StopAtBounds
        model: root.options
        Keys.onShortcutOverride: event => event.accepted = [Qt.Key_Up, Qt.Key_Down, Qt.Key_Return, Qt.Key_Enter, Qt.Key_Space].includes(event.key)
        Keys.onReturnPressed: if (currentIndex >= 0) root.choose(root.options[currentIndex])
        Keys.onEnterPressed: if (currentIndex >= 0) root.choose(root.options[currentIndex])
        Keys.onSpacePressed: if (currentIndex >= 0) root.choose(root.options[currentIndex])

        delegate: RoundRect {
            id: row

            required property string modelData
            required property int index
            readonly property bool current: modelData === root.current
            readonly property string icon: root.icons[index] ?? ""

            x: 2
            width: ListView.view.width - 4
            height: root.rowHeight
            radius: 4
            color: rowTap.pressed ? Theme.pressBack : current || rowHover.hovered ? Theme.optionBack : Qt.alpha(Theme.optionBack, 0)

            Behavior on color { ColorAnimation { duration: Theme.motionFast } }

            Icon {
                x: 14
                y: (parent.height - height) / 2
                visible: row.icon !== ""
                name: row.icon
            }
            UiText {
                x: row.icon !== "" ? 48 : 14
                y: (parent.height - height) / 2
                width: Math.min(implicitWidth, parent.width - x - 48)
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
                id: rowTap

                gesturePolicy: TapHandler.ReleaseWithinBounds
                onTapped: root.choose(row.modelData)
            }
            RoundRect {
                anchors.fill: parent
                radius: 4
                borderWidth: 1
                borderColor: Theme.accentMain
                visible: row.ListView.isCurrentItem
            }
            Accessible.role: Accessible.MenuItem
            Accessible.name: row.modelData
        }
    }
}
