pragma ComponentBehavior: Bound

import QtQuick
import Vlc2.Ui

// Title bar of the Figma "Player" screens ("topbar" 247:447): logo, menu,
// sidebar toggle, breadcrumb, centred title and the window buttons.
Rectangle {
    id: root

    property string title
    property string location
    property bool fullscreen: false
    // Floating over the video (hide-UI mode) instead of docked above it.
    property bool overlay: false
    // Library screens drop the sidebar toggle and the breadcrumb (they have their own).
    property bool compact: false
    // The onboarding preview shows the bar without its menu button.
    property bool menuVisible: true

    signal menuRequested()
    // The library is open beside the player.
    property bool sidebarOpen: false

    signal sidebarRequested()
    signal locationRequested()
    signal minimizeRequested()
    signal maximizeRequested()
    signal fullscreenRequested()
    signal closeRequested()
    signal moveRequested()

    implicitWidth: 1920
    implicitHeight: 40
    color: overlay ? Theme.barOverlay : Theme.bgA3

    DragHandler {
        target: null
        onActiveChanged: if (active) root.moveRequested()
    }
    // Takes the press so it does not fall through to the video underneath.
    TapHandler {
        gesturePolicy: TapHandler.ReleaseWithinBounds
        onDoubleTapped: root.maximizeRequested()
    }

    Icon { x: 13; y: 8; name: "vlc" }

    IconButton {
        x: 51
        y: 6
        width: 28
        height: 28
        radius: 6
        iconName: "more"
        visible: root.menuVisible
        Accessible.name: qsTr("Menu")
        onClicked: root.menuRequested()
    }

    IconButton {
        x: 89
        y: 6
        width: 28
        height: 28
        radius: 6
        iconName: root.sidebarOpen ? "sidebar-active" : "sidebar-left"
        visible: !root.compact
        Accessible.name: qsTr("Toggle sidebar")
        onClicked: root.sidebarRequested()
    }

    Icon { x: 117; y: 8; name: "divider"; visible: !root.compact }

    IconButton {
        id: locationButton

        x: 141
        y: 6
        width: 28 + 4 + locationText.width + 4
        height: 28
        radius: 6
        iconName: "folder"
        visible: !root.compact && root.location !== ""
        Accessible.name: root.location
        onClicked: root.locationRequested()

        contentItem: Item {
            Icon { x: 2; y: 2; name: "folder" }
            UiText {
                id: locationText

                x: 32
                y: 5.5
                text: root.location
                color: Theme.fgA2
                font.pixelSize: 14
            }
        }
    }

    UiText {
        x: (root.width - width) / 2
        y: 11.5
        text: root.title
        color: Theme.fgA2
        font.pixelSize: 14
    }

    Row {
        x: root.width - width - 6
        y: 8

        Repeater {
            model: [
                { icon: "minimize", name: qsTr("Minimize"), action: () => root.minimizeRequested() },
                { icon: "maximize", name: qsTr("Maximize"), action: () => root.maximizeRequested() },
                { icon: root.fullscreen ? "fullscreen-active" : "fullscreen", name: qsTr("Fullscreen"), action: () => root.fullscreenRequested() },
                { icon: "close", name: qsTr("Close"), action: () => root.closeRequested() },
            ]

            IconButton {
                required property var modelData

                width: 36
                height: 24
                iconName: modelData.icon
                Accessible.name: modelData.name
                onClicked: modelData.action()
            }
        }
    }
}
