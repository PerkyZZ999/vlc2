import QtQuick
import Vlc2.Ui
import vlc2_app

// Shared by the player queue and the mini-player queue.
OptionMenu {
    id: root

    required property bool queueVisible
    readonly property var entries: {
        LibraryBridge.revision // qmllint disable confusing-expression-statement
        if (!queueVisible)
            return []
        return JSON.parse(PlayerBridge.queue || "[]").map(entry => Object.assign(entry, { duration: LibraryBridge.duration(entry.path) }))
    }

    options: [
        { label: qsTr("Title A-Z"), order: "title" },
        { label: qsTr("Title Z-A"), order: "title-desc" },
        { label: qsTr("Shortest First"), order: "length" },
        { label: qsTr("By Folder"), order: "folder" },
    ]
    onChosen: index => PlayerBridge.sortQueue(JSON.stringify(entries), options[index].order)
}
