import QtQuick
import Vlc2.Ui

// The panel over the control bar's playlist button (Figma `Queue` 463:831 in
// "Controls", variant queue): tabs for the queue, bookmarks and chapters, and
// the queue itself.
Item {
    id: root

    property alias queue: queue
    property alias chapters: chapters
    property alias bookmarks: bookmarks
    // "queue", "bookmarks" or "chapters".
    property string tab: "queue"

    implicitWidth: 400
    implicitHeight: 946

    RoundRect {
        anchors.fill: parent
        radius: 10
        color: Theme.overlay(Theme.bgB1Transparent)
    }
    RoundRect {
        width: root.width
        height: 50
        topRadius: 10
        bottomRadius: 2
        color: Theme.bgB2
    }

    Repeater {
        model: [
            { name: "queue", label: qsTr("Queue"), icon: "queue" },
            { name: "bookmarks", label: qsTr("Bookmarks"), icon: "bookmarks" },
            { name: "chapters", label: qsTr("Chapters"), icon: "chapters" },
        ].map(entry => Object.assign({ current: entry.name === root.tab }, entry))

        Item {
            id: tab

            required property var modelData
            required property int index

            x: 6 + index * 129.667
            width: 128.667
            height: 50

            Row {
                x: (parent.width - width) / 2
                y: 14
                spacing: 8

                Icon {
                    width: 20
                    height: 20
                    name: tab.modelData.current ? tab.modelData.icon + "-twotone" : tab.modelData.icon
                    color: tab.modelData.current ? figmaColor : Theme.fgA3
                }
                UiText {
                    y: 2.5
                    text: tab.modelData.label
                    color: tab.modelData.current ? Theme.fgA2 : Theme.fgA3
                    font.pixelSize: 12
                }
            }
            Rectangle {
                x: 8
                y: 48
                width: parent.width - 16
                height: 2
                color: Theme.accentMain
                visible: tab.modelData.current
            }
            TapHandler { onTapped: root.tab = tab.modelData.name }
            KeyTarget { radius: 4; onActivated: root.tab = tab.modelData.name }
            Accessible.role: Accessible.PageTab
            Accessible.name: tab.modelData.label
        }
    }

    QueueList {
        id: queue

        y: 52
        width: root.width
        height: root.height - y
        titled: false
        visible: root.tab === "queue"
    }

    BookmarkList {
        id: bookmarks

        y: 51
        width: root.width
        height: root.height - y
        visible: root.tab === "bookmarks"
    }

    ChapterList {
        id: chapters

        y: 51
        width: root.width
        height: root.height - y
        visible: root.tab === "chapters"
    }

    // Presses on the panel must not reach the video underneath.
    TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds }
}
