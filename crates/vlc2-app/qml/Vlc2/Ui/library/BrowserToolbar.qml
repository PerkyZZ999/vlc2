pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui

// Toolbar of the folder browser (Figma screen 970:2703, "Frame 55"): history
// arrows, breadcrumb, item count, sort, view, search, add and more.
Item {
    id: root

    // Folder names from the library root to the current folder.
    property list<string> crumbs
    property int itemCount: 0
    property bool canGoBack: false
    property bool canGoForward: false
    property bool sorted: false
    property bool listView: false
    // Whether the "add" button is offered (Figma shows the toolbar with and without it).
    property bool canAdd: true
    // Right edge of everything left of the add/more buttons.
    readonly property real toolsRight: width - (canAdd ? 80 : 44)
    property alias searchText: search.text

    signal backRequested()
    signal forwardRequested()
    signal crumbSelected(int index)
    signal sortRequested()
    signal viewRequested()
    signal addRequested()
    signal moreRequested()

    implicitWidth: 1663
    implicitHeight: 34

    component ToolButton: IconButton {
        y: 5
        width: 24
        height: 24
        iconColor: Theme.fgA3
    }

    ToolButton {
        iconName: "arrow-left"
        iconColor: Theme.fgA2
        enabled: root.canGoBack
        opacity: enabled ? 1 : 0.3
        Accessible.name: qsTr("Back")
        onClicked: root.backRequested()
    }

    ToolButton {
        x: 36
        iconName: "arrow-right"
        iconColor: Theme.fgA2
        enabled: root.canGoForward
        opacity: enabled ? 1 : 0.3
        Accessible.name: qsTr("Forward")
        onClicked: root.forwardRequested()
    }

    Row {
        x: 70
        y: 7.5
        spacing: 6

        Repeater {
            model: root.crumbs

            Row {
                id: crumb

                required property string modelData
                required property int index
                readonly property bool last: index === root.crumbs.length - 1
                // The folder you are in is emphasised, unless it is the only crumb.
                readonly property bool strong: last && root.crumbs.length > 1

                spacing: 6

                UiText {
                    readonly property color rest: crumb.strong ? Theme.fgA1 : Theme.fgA2

                    text: crumb.modelData
                    lineHeight: 19
                    color: crumbHover.hovered && !crumb.last ? Theme.lift(rest) : rest
                    font.pixelSize: 16
                    font.weight: crumb.strong ? Font.DemiBold : Font.Normal

                    Behavior on color { ColorAnimation { duration: Theme.motionFast } }
                    HoverHandler { id: crumbHover; enabled: !crumb.last }
                    TapHandler { onTapped: root.crumbSelected(crumb.index) }
                }
                UiText {
                    visible: !crumb.last
                    text: "▶"
                    lineHeight: 19
                    color: Theme.fgA4
                    font.pixelSize: 8
                }
            }
        }
    }

    UiText {
        x: root.toolsRight - 433 - width
        y: 8.5
        text: root.itemCount === 1 ? qsTr("1 item") : qsTr("%1 items").arg(root.itemCount)
        color: Theme.fgA3
        font.pixelSize: 14
    }

    ToolButton {
        x: root.toolsRight - 413
        iconName: root.sorted ? "sort-active" : "sort"
        Accessible.name: qsTr("Sort")
        onClicked: root.sortRequested()
    }

    ToolButton {
        x: root.toolsRight - 369
        iconName: root.listView ? "list" : "grid"
        Accessible.name: qsTr("View options")
        onClicked: root.viewRequested()
    }

    RoundRect {
        x: root.toolsRight - 325
        width: 325
        height: 34
        radius: 6
        color: Theme.bgA5

        Icon { x: 8; y: 5; name: "search"; color: Theme.fgA3 }
        UiText {
            x: 42
            y: 8.5
            visible: search.text === ""
            text: qsTr("Search")
            color: Theme.fgA4
            font.pixelSize: 14
        }
        TextInput {
            id: search

            x: 42
            y: 8
            width: parent.width - 50
            clip: true
            color: Theme.fg2
            selectionColor: Theme.bgAccentBright
            selectedTextColor: Theme.fg1
            font.family: Theme.fontFamily
            font.pixelSize: 14
            Accessible.name: qsTr("Search")
        }
    }

    ToolButton {
        x: root.width - 60
        visible: root.canAdd
        iconName: "add"
        Accessible.name: qsTr("Add")
        onClicked: root.addRequested()
    }

    ToolButton {
        x: root.width - 24
        iconName: "more"
        Accessible.name: qsTr("More")
        onClicked: root.moreRequested()
    }
}
