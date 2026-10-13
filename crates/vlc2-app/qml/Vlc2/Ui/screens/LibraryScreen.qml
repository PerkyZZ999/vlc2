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
    // Shows the Home shelves instead of the folder grid.
    property bool showHome: false
    // [{ title, kind?, thumbnail?, progress }]
    property var items: []

    signal itemActivated(int index)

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
        width: toolbar.width + 20
        height: root.height - y - 20
        topMargin: 20
        clip: true
        cellWidth: 336
        cellHeight: 256.75
        boundsBehavior: Flickable.StopAtBounds
        model: root.items
        delegate: MediaCard {
            required property var modelData
            required property int index

            title: modelData.title
            kind: modelData.kind ?? "video"
            thumbnail: modelData.thumbnail ?? ""
            progress: modelData.progress
            onActivated: root.itemActivated(index)
        }
    }
}
