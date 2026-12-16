import QtQuick
import Vlc2.Ui
import vlc2_app
import "LibrarySections.js" as LibrarySections

// Each view has its own navigation history and collapsed folders.
QtObject {
    id: navigation

    property string section: "videos"
    property string folder
    property var playlist: null
    property list<string> backStack
    property list<string> forwardStack
    property list<string> collapsed
    readonly property bool lists: section === "playlists" || section === "network"
    readonly property bool tree: Stored.value("library/view/playlist-tree", false)
    readonly property string kind: section === "videos" ? "video" : section === "music" ? "audio" : ""
    readonly property string root: folder && LibraryBridge.revision >= 0
        ? (LibraryBridge.roots().find(path => folder === path || folder.startsWith(path + "/")) ?? "") : ""
    readonly property string title: ({
        home: qsTr("Home"), videos: qsTr("Videos"), music: qsTr("Music"), network: qsTr("Network"),
        playlists: qsTr("Playlists"), recent: qsTr("Recent"), favorites: qsTr("Favorites"),
    })[section] ?? qsTr("Library")
    readonly property list<string> crumbs: {
        if (lists)
            return playlist ? [title, playlist.title] : [title]
        if (!folder)
            return [title]
        return [title, LibrarySections.title(root)].concat(folder.substring(root.length).split("/").filter(part => part !== ""))
    }

    function open(path) {
        if (folder === path)
            return
        backStack = backStack.concat([folder])
        forwardStack = []
        folder = path
    }

    function reset() {
        folder = ""
        playlist = null
        backStack = []
        forwardStack = []
    }

    function back() {
        if (lists)
            playlist = null
        else if (backStack.length) {
            forwardStack = forwardStack.concat([folder])
            folder = backStack.pop()
        }
    }

    function forward() {
        if (forwardStack.length) {
            backStack = backStack.concat([folder])
            folder = forwardStack.pop()
        }
    }

    function toggleGroup(path) {
        collapsed = collapsed.includes(path) ? collapsed.filter(item => item !== path) : collapsed.concat([path])
    }

    function playlistRows() {
        if (!playlist)
            return JSON.parse(LibraryBridge.playlistsForSection(section === "network"))
        return JSON.parse(tree ? LibraryBridge.playlistTree(playlist.id, collapsed) : LibraryBridge.playlist(playlist.id))
    }

    function folderRows(order) {
        if (folder)
            return JSON.parse(LibraryBridge.folder(folder, order, kind))
        return LibraryBridge.rootsForKind(kind).map(path => ({
            kind: "folder", path, title: LibrarySections.title(path), progress: 0,
        }))
    }
}
