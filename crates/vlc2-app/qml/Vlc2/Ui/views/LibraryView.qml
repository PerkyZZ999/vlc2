import QtQuick
import QtQuick.Dialogs
import Vlc2.Ui
import vlc2_app

// The library screen bound to the media index: folder navigation with
// history, search, and playing a file together with the ones after it.
LibraryScreen {
    id: view

    readonly property Window window: Window.window
    // Current folder; "" lists the library folders themselves.
    property string folder
    property var backStack: []
    property var forwardStack: []
    // Library folder that contains `folder`.
    readonly property string root: LibraryBridge.revision >= 0 ? (LibraryBridge.roots().find(r => folder === r || folder.startsWith(r + "/")) ?? "") : ""
    readonly property var entries: {
        LibraryBridge.revision
        if (toolbar.searchText !== "")
            return JSON.parse(LibraryBridge.search(toolbar.searchText))
        if (folder === "")
            return LibraryBridge.roots().map(path => ({ kind: "folder", path: path, title: name(path), progress: 0 }))
        return JSON.parse(LibraryBridge.folder(folder))
    }

    signal playerRequested()
    signal playRequested(var paths)

    function name(path) {
        return path.substring(path.lastIndexOf("/") + 1)
    }

    function show(path) {
        if (path === folder)
            return
        backStack = backStack.concat([folder])
        forwardStack = []
        folder = path
    }

    // Moves one step through the history; `from` and `to` are the two stacks.
    function step(from, to) {
        if (from.length === 0)
            return [from, to]
        const target = from[from.length - 1]
        const result = [from.slice(0, -1), to.concat([folder])]
        folder = target
        return result
    }

    function activate(entry) {
        if (entry.kind === "folder") {
            toolbar.searchText = ""
            show(entry.path)
            return
        }
        const media = entries.filter(e => e.kind !== "folder")
        playRequested(media.slice(media.indexOf(entry)).map(e => e.path))
    }

    topBar.title: PlayerBridge.title || qsTr("VLC Media Player")
    topBar.fullscreen: window.visibility === Window.FullScreen
    topBar.onMoveRequested: window.startSystemMove()
    topBar.onMinimizeRequested: window.showMinimized()
    topBar.onMaximizeRequested: window.visibility === Window.Maximized ? window.showNormal() : window.showMaximized()
    topBar.onFullscreenRequested: window.visibility === Window.FullScreen ? window.showNormal() : window.showFullScreen()
    topBar.onCloseRequested: window.close()

    sidebar.current: "videos"
    sidebar.onAddRequested: folderDialog.open()

    toolbar.crumbs: folder === "" ? [qsTr("Library")] : [qsTr("Library"), name(root)].concat(folder.substring(root.length).split("/").filter(part => part !== ""))
    toolbar.canGoBack: backStack.length > 0
    toolbar.canGoForward: forwardStack.length > 0
    toolbar.onBackRequested: [backStack, forwardStack] = step(backStack, forwardStack)
    toolbar.onForwardRequested: [forwardStack, backStack] = step(forwardStack, backStack)
    toolbar.onCrumbSelected: index => show(index === 0 ? "" : root + folder.substring(root.length).split("/").slice(0, index).join("/"))
    toolbar.onAddRequested: folderDialog.open()

    items: entries
    Component.onCompleted: AppContext.foldersToAdd().forEach(path => LibraryBridge.addFolder(path))
    onItemActivated: index => activate(entries[index])

    FolderDialog {
        id: folderDialog

        title: qsTr("Add a folder to the library")
        onAccepted: LibraryBridge.addFolder(selectedFolder)
    }

    // Until the mini-player exists (S5), Esc returns to what is playing.
    Shortcut {
        sequence: AppContext.shortcut("exit_fullscreen")
        enabled: view.visible && !PlayerBridge.idle
        onActivated: view.playerRequested()
    }

    // Playback history: count each local file once per load, remember where it is, resume there.
    Connections {
        target: PlayerBridge

        property string counted

        function onMediaChanged() {
            const path = PlayerBridge.path
            if (path === counted || !path.startsWith("/"))
                return
            counted = path
            const resume = LibraryBridge.resumePosition(path)
            LibraryBridge.recordPlay(path)
            if (resume > 5)
                PlayerBridge.seek(resume)
        }
    }

    Timer {
        interval: 5000
        repeat: true
        running: !PlayerBridge.idle && !PlayerBridge.paused && PlayerBridge.duration > 0
        onTriggered: LibraryBridge.saveProgress(PlayerBridge.path, PlayerBridge.position, PlayerBridge.duration)
    }
}
