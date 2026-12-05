pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui

// Bookmarks tab of the queue panel (Figma `Controls`, variant bookmarks
// 6320:13763): the count, "remove" and "add", then each bookmark with its
// position to the millisecond. `bookmarks` are `{ id, position, title }`.
Item {
    id: root

    property var bookmarks: []
    // Row picked with a click; "remove" takes it out.
    property int selected: -1

    signal addRequested()
    signal removeRequested(var id)
    signal chosen(real position)
    signal renameRequested(var id, string title)

    function stamp(seconds) {
        const part = (value, digits) => String(Math.floor(value)).padStart(digits, "0")
        return "%1:%2:%3:%4".arg(part(seconds / 3600, 2)).arg(part(seconds / 60 % 60, 2)).arg(part(seconds % 60, 2)).arg(part(seconds * 1000 % 1000, 3))
    }

    onBookmarksChanged: selected = -1

    UiText {
        x: 28
        y: 23.5
        text: root.bookmarks.length === 1 ? qsTr("1 Bookmark") : qsTr("%1 Bookmarks").arg(root.bookmarks.length)
        color: Theme.fgA3
        font.pixelSize: 14
    }

    component HeaderButton: IconButton {
        y: 17
        width: 30
        iconColor: Theme.fgA3
    }

    HeaderButton {
        x: root.width - 83
        iconName: "remove"
        enabled: root.selected >= 0
        Accessible.name: qsTr("Remove the bookmark")
        onClicked: root.removeRequested(root.bookmarks[root.selected].id)
    }
    HeaderButton {
        x: root.width - 47
        iconName: "add"
        Accessible.name: qsTr("Bookmark this position")
        onClicked: root.addRequested()
    }

    ListView {
        y: 65
        width: root.width
        height: root.height - y
        clip: true
        leftMargin: 20
        rightMargin: 20
        bottomMargin: 20
        spacing: 12
        boundsBehavior: Flickable.StopAtBounds
        model: root.bookmarks

        delegate: RoundRect {
            id: row

            required property var modelData
            required property int index

            width: root.width - 40
            height: 32
            radius: 4
            color: index === root.selected || rowHover.hovered ? Theme.optionBack : Qt.alpha(Theme.optionBack, 0)

            Behavior on color { ColorAnimation { duration: Theme.motionFast } }

            UiText {
                y: 7.5
                width: parent.width - position.width - 12
                text: row.modelData.title
                color: Theme.fgA1
                elide: Text.ElideRight
                font.pixelSize: 14
            }
            UiText {
                id: position

                x: parent.width - width - 4 // Figma ends the time 4 px inside the row
                y: 7.5
                text: root.stamp(row.modelData.position)
                color: Theme.fgA3
                font.pixelSize: 14
            }
            HoverHandler { id: rowHover }
            TapHandler {
                onTapped: {
                    root.selected = row.index
                    root.chosen(row.modelData.position)
                }
                onDoubleTapped: root.renameRequested(row.modelData.id, row.modelData.title)
            }
            KeyTarget {
                radius: 4
                walking: true
                onActivated: {
                    root.selected = row.index
                    root.chosen(row.modelData.position)
                }
            }
            Accessible.role: Accessible.ListItem
            Accessible.name: row.modelData.title
        }
    }
}
