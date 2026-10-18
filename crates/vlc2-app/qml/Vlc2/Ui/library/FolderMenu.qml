import QtQuick
import Vlc2.Ui
import vlc2_app

// Figma `folder context menu` 2139:8935, opened from a browser's "more" button;
// rows without an action wait for their feature and are dimmed.
OptionMenu {
    id: root

    // The folder on show; empty at the top of a section.
    property string folder
    // "Use the media library" off: adding and rescanning do nothing.
    property bool scanning: true

    signal addFolderRequested()
    signal addFileRequested()
    // Add Subtitles / Audio Tracks for the folder; `kind` is "subtitle" or "audio".
    signal tracksRequested(string kind, string folder)
    signal infoRequested(string folder)

    readonly property var actions: [
        { label: qsTr("Add File"), icon: "add", run: root.scanning ? () => root.addFileRequested() : undefined },
        { label: qsTr("Add Folder"), icon: "new-folder-twotone", run: root.scanning ? () => root.addFolderRequested() : undefined },
        { label: qsTr("Edit Subtitle Tracks"), icon: "subtitles-twotone", run: folder !== "" ? () => root.tracksRequested("subtitle", root.folder) : undefined },
        { label: qsTr("Edit Audio Tracks"), icon: "audio-twotone", run: folder !== "" ? () => root.tracksRequested("audio", root.folder) : undefined },
        { label: qsTr("Resync"), icon: "refresh-twotone", run: root.scanning ? () => LibraryBridge.roots().forEach(path => LibraryBridge.addFolder(path)) : undefined },
        { label: qsTr("Info"), icon: "info-twotone", run: folder !== "" ? () => root.infoRequested(root.folder) : undefined },
    ]

    options: actions.map(action => ({ label: action.label, icon: action.icon, enabled: !!action.run }))
    onChosen: index => actions[index].run()
}
