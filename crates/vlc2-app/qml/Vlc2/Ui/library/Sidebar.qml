pragma ComponentBehavior: Bound
import QtQuick
import Vlc2.Ui
import "../icons/IconData.js" as IconData
import "LibrarySections.js" as LibrarySections

// Expanded library sidebar (Figma `sidebar` 848:1996, as placed in screen
// 970:2703): a rounded panel with the library sections.
Rectangle {
    id: root

    // "home", "videos", "music", "network", "playlists" or "recent"
    property string current: "home"
    // Home is hidden when "Use the media library" is off.
    property bool home: true
    // At the top of the current section (Figma: accent icon, bright label) or in
    // a folder below it (filled grey icon).
    property bool atRoot: true

    signal selected(string section)
    signal addRequested()
    // Icon rail, the same width and icons as the library beside the player. No Figma frame:
    // labels hide, the panel narrows, and a chevron at the bottom brings the labels back.
    property bool collapsed: false
    signal collapseRequested()

    implicitWidth: collapsed ? 50 : 217
    implicitHeight: 1040
    color: Theme.bgB1Transparent

    HoverHandler { id: sideHover }

    RoundRect {
        x: 8
        y: 8
        width: root.width - 16
        height: root.height - 16
        radius: 6
        color: Theme.bgA4
    }

    Repeater {
        model: LibrarySections.visible([
            { section: "home", icon: "home", label: qsTr("Home") },
            { section: "videos", icon: "videos", label: qsTr("Videos") },
            { section: "music", icon: "songs", label: qsTr("Music") },
            { section: "network", icon: "streaming", label: qsTr("Network") },
            { section: "playlists", icon: "playlist", label: qsTr("Playlists") },
            { section: "recent", icon: "recent", label: qsTr("Recent") },
            { section: "", icon: "add", label: qsTr("Add item") },
        ], root.home)

        Item {
            id: item

            required property var modelData
            required property int index
            readonly property bool current: modelData.section !== "" && root.current === modelData.section
            readonly property string iconState: !current ? "" : root.atRoot ? "-active" : "-selected"
            // In Figma the Videos icon sits in a 32 px wrapper, the others in 30 px ones.
            readonly property real wrapper: modelData.section === "videos" ? 32 : 30

            x: root.collapsed ? 9 : 24
            y: 60 - 40 + index * 46
            width: root.collapsed ? 32 : root.width - 48
            height: 32

            RoundRect {
                x: -8
                width: parent.width + 16
                height: parent.height
                radius: 4
                color: tap.pressed ? Theme.pressBack : hover.hovered ? Theme.hoverBack : Qt.alpha(Theme.hoverBack, 0)

                Behavior on color { ColorAnimation { duration: Theme.motionFast } }
            }
            Icon {
                x: (item.wrapper - 24) / 2
                y: 4
                name: IconData.icons[item.modelData.icon + item.iconState] ? item.modelData.icon + item.iconState : item.modelData.icon
            }
            UiText {
                visible: !root.collapsed
                x: item.wrapper + 8
                y: 7.5
                text: item.modelData.label
                color: item.current && root.atRoot ? Theme.fg2 : hover.hovered ? Theme.lift(Theme.fgA2) : Theme.fgA2
                font.pixelSize: 14

                Behavior on color { ColorAnimation { duration: Theme.motionFast } }
            }
            HoverHandler { id: hover }
            TapHandler {
                id: tap

                onTapped: item.modelData.section === "" ? root.addRequested() : root.selected(item.modelData.section)
            }
            KeyTarget { walking: true; onActivated: item.modelData.section === "" ? root.addRequested() : root.selected(item.modelData.section) }
            Accessible.role: Accessible.Button
            Accessible.name: item.modelData.label
        }
    }

    Icon {
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 16
        name: root.collapsed ? "chevron-right" : "chevron-left"
        // Hidden at rest while expanded, so the Figma sidebar still matches. Always shown once collapsed.
        opacity: root.collapsed || sideHover.hovered ? 1 : 0
        color: collapseHover.hovered ? Theme.lift(Theme.fgA3) : Theme.fgA3

        Behavior on opacity { NumberAnimation { duration: Theme.motionFast } }
        HoverHandler { id: collapseHover }
        TapHandler { onTapped: root.collapseRequested() }
        Accessible.role: Accessible.Button
        Accessible.name: root.collapsed ? qsTr("Expand sidebar") : qsTr("Collapse sidebar")
    }
}
