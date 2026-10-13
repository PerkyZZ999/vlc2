import QtQuick
import QtQuick.Dialogs
import Vlc2.Ui
import vlc2_app

// The library screen bound to the media index: the Home shelves, folder
// navigation with history, search, and playing a file together with the ones after it.
LibraryScreen {
    id: view

    readonly property Window window: Window.window
    // Sidebar section; all but "home" show the folder browser for now. Home comes first once there is something on it.
    property string section: "videos"
    readonly property var shelves: LibraryBridge.revision >= 0 ? JSON.parse(LibraryBridge.home()) : ({})
    // Current folder; "" lists the library folders themselves.
    property string folder
    property var backStack: []
    property var forwardStack: []
    // Library folder that contains `folder`.
    readonly property string root: LibraryBridge.revision >= 0 ? (LibraryBridge.roots().find(r => folder === r || folder.startsWith(r + "/")) ?? "") : ""
    // Name of a `SortOrder` of the index.
    property string sortOrder: "title"
    readonly property var sortOrders: [
        { order: "unwatched", label: qsTr("Unwatched First") },
        { order: "watched", label: qsTr("Watched First") },
        { order: "newest", label: qsTr("Newest First") },
        { order: "oldest", label: qsTr("Oldest First") },
        { order: "title", label: qsTr("Title A-Z") },
        { order: "title-desc", label: qsTr("Title Z-A") },
        { order: "artist", label: qsTr("Artist A-Z") },
        { order: "artist-desc", label: qsTr("Artist Z-A") },
        // The index has no album, track or disc tags yet.
        { label: qsTr("Album A-Z") },
        { label: qsTr("Album Z-A") },
        { label: qsTr("Track Number Ascending") },
        { label: qsTr("Track Number Descending") },
        { order: "title", label: qsTr("URI Ascending") },
        { order: "title-desc", label: qsTr("URI Descending") },
        { label: qsTr("Disc Number Ascending") },
        { label: qsTr("Disc Number Descending") },
    ]
    readonly property var entries: {
        LibraryBridge.revision
        let found
        if (toolbar.searchText !== "")
            found = JSON.parse(LibraryBridge.search(toolbar.searchText, sortOrder))
        else if (folder === "")
            found = LibraryBridge.roots().map(path => ({ kind: "folder", path: path, title: name(path), progress: 0 }))
        else
            found = JSON.parse(LibraryBridge.folder(folder, sortOrder))
        found.forEach(entry => entry.playing = entry.path === PlayerBridge.path)
        return found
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

    // Opens a folder, or plays a file followed by the rest of `siblings`.
    function activate(entry, siblings) {
        if (entry.kind === "folder") {
            toolbar.searchText = ""
            section = "videos"
            show(entry.path)
            return
        }
        const media = siblings.filter(e => e.kind !== "folder")
        playRequested(media.slice(media.indexOf(entry)).map(e => e.path))
    }

    topBar.title: PlayerBridge.title || qsTr("VLC Media Player")
    topBar.fullscreen: window.visibility === Window.FullScreen
    topBar.onMoveRequested: window.startSystemMove()
    topBar.onMinimizeRequested: window.showMinimized()
    topBar.onMaximizeRequested: window.visibility === Window.Maximized ? window.showNormal() : window.showMaximized()
    topBar.onFullscreenRequested: window.visibility === Window.FullScreen ? window.showNormal() : window.showFullScreen()
    topBar.onCloseRequested: window.close()

    showHome: section === "home" && toolbar.searchText === ""
    home.watching: shelves.watching
    home.listening: shelves.listening
    home.folders: shelves.folders
    home.onShelfRequested: shelf => shelf === "folders" && sidebar.selected("videos")
    home.onActivated: entry => activate(entry, entry.kind === "audio" ? shelves.listening : [entry])

    sidebar.current: section
    sidebar.atRoot: showHome || folder === ""
    sidebar.onSelected: name => {
        toolbar.searchText = ""
        section = name
        if (name !== "home")
            show("")
    }
    sidebar.onAddRequested: folderDialog.open()

    toolbar.crumbs: showHome ? [qsTr("Home")] : folder === "" ? [qsTr("Library")] : [qsTr("Library"), name(root)].concat(folder.substring(root.length).split("/").filter(part => part !== ""))
    toolbar.canGoBack: backStack.length > 0
    toolbar.canGoForward: forwardStack.length > 0
    toolbar.onBackRequested: [backStack, forwardStack] = step(backStack, forwardStack)
    toolbar.onForwardRequested: [forwardStack, backStack] = step(forwardStack, backStack)
    toolbar.onCrumbSelected: index => showHome || show(index === 0 ? "" : root + folder.substring(root.length).split("/").slice(0, index).join("/"))
    toolbar.onAddRequested: folderDialog.open()
    toolbar.canAdd: !showHome
    toolbar.sorted: sortOrder !== "title"
    toolbar.onSortRequested: sortMenu.openAt(toolbar.mapToItem(view, toolbar.toolsRight - 413, 44))
    toolbar.onViewRequested: viewMenu.openAt(toolbar.mapToItem(view, toolbar.toolsRight - 369, 44))
    toolbar.onMoreRequested: folderMenu.openAt(toolbar.mapToItem(view, toolbar.width - 265, 44))
    onItemMenuRequested: (index, position) => {
        if (entries[index].kind === "folder")
            return
        fileMenu.entry = entries[index]
        fileMenu.openAt(position)
    }

    items: showHome ? shelves.watching.concat(shelves.listening, shelves.folders) : entries
    Component.onCompleted: {
        AppContext.foldersToAdd().forEach(path => LibraryBridge.addFolder(path))
        if (shelves.watching.length + shelves.listening.length + shelves.folders.length > 0)
            section = "home"
    }
    onItemActivated: index => activate(entries[index], entries)

    OptionMenu {
        id: viewMenu

        options: [
            { label: qsTr("Grid View"), icon: "grid", checked: !view.listView },
            { label: qsTr("List View"), icon: "list", checked: view.listView },
        ]
        onChosen: index => view.listView = index === 1
    }

    OptionMenu {
        id: sortMenu

        // The two URI orders are the title orders: only the first match is checked.
        options: view.sortOrders.map((option, index) => ({
            label: option.label,
            enabled: !!option.order,
            checked: view.sortOrders.findIndex(o => o.order === view.sortOrder) === index,
        }))
        onChosen: index => view.sortOrder = view.sortOrders[index].order
    }

    // Figma `file context menu` 2404:13340; rows without an action wait for their feature.
    OptionMenu {
        id: fileMenu

        property var entry: ({})
        readonly property var actions: [
            { label: qsTr("Play"), icon: "playback-twotone", run: () => view.activate(entry, view.entries) },
            { label: qsTr("Mark as Watched"), icon: "check-selected-twotone", run: () => LibraryBridge.markWatched(entry.path) },
            { label: qsTr("Favorite"), icon: "favorite-twotone" },
            { label: qsTr("Stream"), icon: "streaming-twotone" },
            { label: qsTr("Convert"), icon: "swap-twotone" },
            { label: qsTr("Add to Queue"), icon: "queue-twotone", run: () => PlayerBridge.enqueue(entry.path) },
            { label: qsTr("Add to Playlist"), icon: "playlist-twotone" },
            { label: qsTr("Show in File Explorer"), icon: "folder-twotone", run: () => Qt.openUrlExternally("file://" + entry.path.substring(0, entry.path.lastIndexOf("/"))) },
            { label: qsTr("Go to Source"), icon: "arrow-right-twotone" },
            { label: qsTr("Add Subtitle Tracks"), icon: "subtitles-twotone" },
            { label: qsTr("Add Audio Tracks"), icon: "audio-twotone" },
            { label: qsTr("Properties & Metadata"), icon: "info-twotone" },
        ]

        options: actions.map(action => ({ label: action.label, icon: action.icon, enabled: !!action.run }))
        onChosen: index => actions[index].run()
    }

    // Figma `folder context menu` 2139:8935, opened from the toolbar's "more" button.
    OptionMenu {
        id: folderMenu

        readonly property var actions: [
            { label: qsTr("Add File"), icon: "add" },
            { label: qsTr("Add Folder"), icon: "new-folder-twotone", run: () => folderDialog.open() },
            { label: qsTr("Edit Subtitle Tracks"), icon: "subtitles-twotone" },
            { label: qsTr("Edit Audio Tracks"), icon: "audio-twotone" },
            { label: qsTr("Resync"), icon: "refresh-twotone", run: () => LibraryBridge.roots().forEach(path => LibraryBridge.addFolder(path)) },
            { label: qsTr("Info"), icon: "info-twotone" },
        ]

        options: actions.map(action => ({ label: action.label, icon: action.icon, enabled: !!action.run }))
        onChosen: index => actions[index].run()
    }

    FileDialog {
        id: queueDialog

        title: qsTr("Add to the queue")
        fileMode: FileDialog.OpenFiles
        onAccepted: selectedFiles.forEach(file => PlayerBridge.enqueue(file))
    }

    FolderDialog {
        id: folderDialog

        title: qsTr("Add a folder to the library")
        onAccepted: LibraryBridge.addFolder(selectedFolder)
    }

    miniPlayer.visible: view.visible && !PlayerBridge.idle
    miniPlayer.title: PlayerBridge.title
    miniPlayer.folder: PlayerBridge.path.startsWith("/") ? name(PlayerBridge.path.substring(0, PlayerBridge.path.lastIndexOf("/"))) : ""
    miniPlayer.artist: PlayerBridge.artist
    miniPlayer.progress: PlayerBridge.duration > 0 ? PlayerBridge.position / PlayerBridge.duration : 0
    miniPlayer.playing: !PlayerBridge.paused
    miniPlayer.onCloseRequested: PlayerBridge.stop()
    miniPlayer.onExpandRequested: view.playerRequested()
    miniPlayer.onPreviousRequested: PlayerBridge.previous()
    miniPlayer.onNextRequested: PlayerBridge.next()
    miniPlayer.onPlayPauseRequested: PlayerBridge.togglePause()
    miniPlayer.onSeekRequested: fraction => PlayerBridge.seek(fraction * PlayerBridge.duration)
    miniPlayer.onQueueRequested: miniPlayer.queueOpen = !miniPlayer.queueOpen
    miniPlayer.queue.entries: {
        LibraryBridge.revision
        return JSON.parse(PlayerBridge.queue || "[]").map(entry => Object.assign(entry, { duration: LibraryBridge.duration(entry.path) }))
    }
    miniPlayer.queue.onPlayRequested: index => PlayerBridge.playQueued(index)
    miniPlayer.queue.onRemoveRequested: index => PlayerBridge.removeQueued(index)
    miniPlayer.queue.onMoveRequested: (from, to) => PlayerBridge.moveQueued(from, to)
    miniPlayer.queue.onAddRequested: queueDialog.open()

    // Playback history: count each local file once per load, remember where it is, resume there.
    Connections {
        target: PlayerBridge

        property string counted

        function onMediaChanged() {
            const path = PlayerBridge.path
            if (!path.startsWith("/"))
                return
            if (PlayerBridge.music)
                LibraryBridge.saveTags(path, PlayerBridge.title, PlayerBridge.artist)
            if (path === counted)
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
