import QtQuick
import Vlc2.Ui

// Expanded library sidebar (Figma `sidebar` 848:1996, as placed in screen
// 970:2703): a rounded panel with the library sections.
Rectangle {
    id: root

    // "home", "videos", "music", "network", "playlists" or "recent"
    property string current: "home"

    signal selected(string section)
    signal addRequested()

    implicitWidth: 217
    implicitHeight: 1040
    color: Theme.bgB1Transparent

    RoundRect {
        x: 8
        y: 8
        width: root.width - 16
        height: root.height - 16
        radius: 6
        color: Theme.bgA4
    }

    Repeater {
        model: [
            { section: "home", icon: "home", label: qsTr("Home") },
            { section: "videos", icon: "videos", label: qsTr("Videos") },
            { section: "music", icon: "songs", label: qsTr("Music") },
            { section: "network", icon: "streaming", label: qsTr("Network") },
            { section: "playlists", icon: "playlist", label: qsTr("Playlists") },
            { section: "recent", icon: "recent", label: qsTr("Recent") },
            { section: "", icon: "add", label: qsTr("Add item") },
        ]

        Item {
            id: item

            required property var modelData
            required property int index
            readonly property bool current: modelData.section !== "" && root.current === modelData.section
            // Figma's selected icons sit in a 32 px wrapper, the others in a 30 px one.
            readonly property real wrapper: current ? 32 : 30

            x: 24
            y: 60 - 40 + index * 46
            width: root.width - 48
            height: 32

            RoundRect {
                x: -8
                width: parent.width + 16
                height: parent.height
                radius: 4
                color: hover.hovered ? Theme.bgA1 : "transparent"
            }
            Icon {
                x: (item.wrapper - 24) / 2
                y: 4
                name: item.current ? item.modelData.icon + "-selected" : item.modelData.icon
            }
            UiText {
                x: item.wrapper + 8
                y: 7.5
                text: item.modelData.label
                color: Theme.fgA2
                font.pixelSize: 14
            }
            HoverHandler { id: hover }
            TapHandler { onTapped: item.modelData.section === "" ? root.addRequested() : root.selected(item.modelData.section) }
            Accessible.role: Accessible.Button
            Accessible.name: item.modelData.label
        }
    }
}
