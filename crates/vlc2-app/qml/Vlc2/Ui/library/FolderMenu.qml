import QtQuick
import Vlc2.Ui
import vlc2_app

// Figma `folder context menu` 2139:8935, opened from a browser's "more" button;
// rows without an action wait for their feature and are dimmed.
OptionMenu {
    id: root

    // The folder on show; empty at the top of a section.
    property string folder

    signal addFolderRequested()
    signal subtitlesRequested(string folder)

    readonly property var actions: [
        { label: qsTr("Add File"), icon: "add" },
        { label: qsTr("Add Folder"), icon: "new-folder-twotone", run: () => root.addFolderRequested() },
        { label: qsTr("Edit Subtitle Tracks"), icon: "subtitles-twotone", run: folder !== "" ? () => root.subtitlesRequested(root.folder) : undefined },
        { label: qsTr("Edit Audio Tracks"), icon: "audio-twotone" },
        { label: qsTr("Resync"), icon: "refresh-twotone", run: () => LibraryBridge.roots().forEach(path => LibraryBridge.addFolder(path)) },
        { label: qsTr("Info"), icon: "info-twotone" },
    ]

    options: actions.map(action => ({ label: action.label, icon: action.icon, enabled: !!action.run }))
    onChosen: index => actions[index].run()
}
