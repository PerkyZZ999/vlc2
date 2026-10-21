pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui

// The play queue as Figma draws it twice: in the `Miniplayer` (970:3180) under
// a "Queue" title, and in the player's queue panel (463:831) under its tabs,
// there with repeat and shuffle. The item count with the total length, then
// the queued files. Entries are `{ title, duration (seconds, 0 = unknown), current }`.
Item {
    id: root

    property var entries: []
    // Row picked with a click; "remove" takes it out.
    property int selected: -1
    // The mini-player's form (with the title) or the player panel's.
    property bool titled: true
    property bool repeating: false
    property bool shuffled: false
    readonly property real offset: titled ? 58 : 0
    readonly property real inset: titled ? 28 : 20
    readonly property real totalDuration: entries.reduce((sum, entry) => sum + (entry.duration ?? 0), 0)

    signal playRequested(int index)
    signal removeRequested(int index)
    signal moveRequested(int from, int to)
    signal addRequested()
    signal repeatRequested()
    signal shuffleRequested()
    // `position` is in window coordinates, under the sort button.
    signal sortRequested(point position)

    function clock(seconds) {
        const s = Math.round(seconds)
        const pad = n => String(n).padStart(2, "0")
        return s >= 3600 ? Math.floor(s / 3600) + ":" + pad(Math.floor(s / 60) % 60) + ":" + pad(s % 60) : pad(Math.floor(s / 60)) + ":" + pad(s % 60)
    }

    function span(seconds) {
        const minutes = Math.round(seconds / 60)
        return minutes >= 60 ? qsTr("%1h %2m").arg(Math.floor(minutes / 60)).arg(minutes % 60) : qsTr("%1m").arg(minutes)
    }

    implicitWidth: 391
    implicitHeight: 339
    onEntriesChanged: if (selected >= entries.length) selected = -1

    RoundRect {
        width: root.width
        height: 58
        topRadius: 14
        bottomRadius: 2
        color: Theme.bgA5
        visible: root.titled
    }
    UiText {
        y: 20
        width: root.width
        horizontalAlignment: Text.AlignHCenter
        visible: root.titled
        text: qsTr("Queue")
        color: Theme.fgA2
        font.pixelSize: 16
    }

    UiText {
        x: root.inset + 8
        y: root.offset + 24.5
        text: (root.entries.length === 1 ? qsTr("1 item") : qsTr("%1 items").arg(root.entries.length)) + (root.totalDuration > 0 ? " - " + root.span(root.totalDuration) : "")
        color: Theme.fgA3
        font.pixelSize: 14
    }

    component HeaderButton: IconButton {
        // Icon position from the right edge, as Figma places it.
        property real fromRight

        x: root.width - fromRight - 3
        y: root.offset + 17
        width: 30
        iconColor: Theme.fgA3
    }

    HeaderButton {
        id: sortButton

        fromRight: root.titled ? 140 : 200
        iconName: "sort"
        enabled: root.entries.length > 1
        Accessible.name: qsTr("Sort")
        onClicked: root.sortRequested(sortButton.mapToItem(null, 0, sortButton.height + 4))
    }
    HeaderButton {
        fromRight: 161
        visible: !root.titled
        iconName: "repeat-right"
        iconColor: root.repeating ? Theme.accentMain : Theme.fgA3
        Accessible.name: qsTr("Repeat")
        onClicked: root.repeatRequested()
    }
    HeaderButton {
        fromRight: 119
        visible: !root.titled
        iconName: "shuffle-right"
        iconColor: root.shuffled ? Theme.accentMain : Theme.fgA3
        Accessible.name: qsTr("Shuffle")
        onClicked: root.shuffleRequested()
    }
    HeaderButton {
        fromRight: root.titled ? 96 : 80
        iconName: "remove"
        enabled: root.selected >= 0
        Accessible.name: qsTr("Remove from the queue")
        onClicked: {
            root.removeRequested(root.selected)
            root.selected = -1
        }
    }
    HeaderButton { fromRight: root.titled ? 52 : 44; iconName: "add"; Accessible.name: qsTr("Add to the queue"); onClicked: root.addRequested() }

    ListView {
        id: list

        x: root.inset
        y: root.offset + (root.titled ? 66 : 68)
        width: root.width - 2 * root.inset
        height: root.height - y
        clip: true
        spacing: 12
        boundsBehavior: Flickable.StopAtBounds
        model: root.entries

        delegate: Item {
            id: row

            required property var modelData
            required property int index

            width: list.width
            height: 32
            z: grip.active ? 1 : 0

            RoundRect {
                x: -8
                width: parent.width + 16
                height: parent.height
                radius: 4
                color: root.selected === row.index || grip.active ? Theme.bgA1 : rowHover.hovered ? Theme.optionBack : Qt.alpha(Theme.optionBack, 0)

                Behavior on color { ColorAnimation { duration: Theme.motionFast } }
            }
            Icon {
                x: 4
                y: 4
                name: "move"

                DragHandler {
                    id: grip

                    target: row
                    xAxis.enabled: false
                    cursorShape: Qt.SizeVerCursor
                    onActiveChanged: {
                        if (active)
                            return
                        const to = Math.max(0, Math.min(root.entries.length - 1, Math.round(row.y / 44)))
                        if (to !== row.index) {
                            root.selected = -1
                            root.moveRequested(row.index, to)
                        }
                        else {
                            list.forceLayout()
                        }
                    }
                }
            }
            UiText {
                x: 42
                y: 7.5
                width: Math.min(implicitWidth, row.width - x - 60)
                text: row.modelData.title
                color: row.modelData.current ? Theme.accentMain : Theme.fgA1
                elide: Text.ElideRight
                font.pixelSize: 14
            }
            UiText {
                x: row.width - 4 - width
                y: 7.5
                visible: (row.modelData.duration ?? 0) > 0
                text: root.clock(row.modelData.duration ?? 0)
                horizontalAlignment: Text.AlignRight
                color: Theme.fgA3
                font.pixelSize: 14
            }
            HoverHandler { id: rowHover }
            TapHandler {
                onTapped: root.selected = row.index
                onDoubleTapped: root.playRequested(row.index)
            }
            KeyTarget { radius: 4; walking: true; onActivated: root.playRequested(row.index) }
            Accessible.role: Accessible.ListItem
            Accessible.name: row.modelData.title
        }
    }
}
