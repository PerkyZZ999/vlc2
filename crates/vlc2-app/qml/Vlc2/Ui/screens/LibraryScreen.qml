pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui

// Figma library screen (970:2703): title bar, sidebar and the folder browser
// with its toolbar and card grid.
Rectangle {
    id: root

    property alias topBar: topBar
    property alias sidebar: sidebar
    property alias toolbar: toolbar
    property alias home: home
    property alias miniPlayer: miniPlayer
    // The mini-player sits in the bottom-right corner (970:3308), or the bottom-left one
    // (970:3792); dragging its picture moves it to the nearer one.
    property bool miniPlayerOnLeft: false
    // Shows the Home shelves instead of the folder grid.
    property bool showHome: false
    // Rows instead of cards (Figma 970:3792).
    property bool listView: false
    // [{ title, kind?, thumbnail?, progress, playing? }]
    property var items: []

    signal itemActivated(int index)
    // `position` is in this screen's coordinates.
    signal itemMenuRequested(int index, point position)

    implicitWidth: 1920
    implicitHeight: 1080
    color: Theme.bgB1Transparent

    TopBar {
        id: topBar

        width: root.width
        overlay: true
        compact: true
    }

    Sidebar {
        id: sidebar

        y: topBar.height
        height: root.height - y
    }

    BrowserToolbar {
        id: toolbar

        x: sidebar.width + 20
        y: topBar.height + 20
        width: root.width - x - 20
        itemCount: root.items.length
        listView: root.listView
    }

    RoundRect {
        x: toolbar.x
        y: toolbar.y + 50.5
        width: toolbar.width
        height: 1
        color: Theme.dividerDim
    }

    HomeShelves {
        id: home

        x: toolbar.x
        y: toolbar.y + 51 + 17
        width: toolbar.width
        height: root.height - y
        visible: root.showHome
    }

    GridView {
        visible: !root.showHome
        x: toolbar.x
        y: toolbar.y + 51
        // One column gap wider than the toolbar, so the last column needs no gap after it.
        width: toolbar.width + (root.listView ? 10 : 20)
        height: root.height - y - 20
        topMargin: root.listView ? 30 : 20
        clip: true
        cellWidth: root.listView ? 416 : 336
        cellHeight: root.listView ? 42 : 256.75
        boundsBehavior: Flickable.StopAtBounds
        model: root.items
        delegate: root.listView ? row : card
    }

    MiniPlayer {
        id: miniPlayer

        x: root.miniPlayerOnLeft ? 6 : root.width - width - 6
        y: root.height - height - 6
        maxHeight: root.height - topBar.height - 12
        visible: false
        onDropped: {
            root.miniPlayerOnLeft = x + width / 2 < root.width / 2
            x = Qt.binding(() => root.miniPlayerOnLeft ? 6 : root.width - width - 6)
        }
    }

    Component {
        id: card

        MediaCard {
            required property var modelData
            required property int index

            title: modelData.title
            kind: modelData.kind ?? "video"
            streams: modelData.streams ?? false
            thumbnail: modelData.thumbnail ?? ""
            progress: modelData.progress
            onActivated: root.itemActivated(index)
            onMenuRequested: position => root.itemMenuRequested(index, mapToItem(root, position))
        }
    }

    Component {
        id: row

        MediaRow {
            required property var modelData
            required property int index

            title: modelData.title
            kind: modelData.kind ?? "video"
            streams: modelData.streams ?? false
            thumbnail: modelData.thumbnail ?? ""
            progress: modelData.progress
            playing: modelData.playing ?? false
            onActivated: root.itemActivated(index)
            onMenuRequested: position => root.itemMenuRequested(index, mapToItem(root, position))
        }
    }
}
