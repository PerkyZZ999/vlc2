pragma ComponentBehavior: Bound

import QtCore
import QtQuick
import QtQuick.Dialogs
import Vlc2.Ui
import vlc2_app
import "../player/Clock.js" as Clock
import "../library/LibrarySections.js" as LibrarySections

// The library screen bound to the media index: the Home shelves, folder
// navigation with history, search, and playing a file together with the ones after it.
LibraryScreen {
    id: view

    // Sidebar section. "videos" and "music" browse the folders for that kind of media, "network" for both.
    // Home comes first once there is something on it.
    property string section: "videos"
    // Playlist entries grouped by folder. No Figma frame: folder rows are the library's own.
    readonly property bool tree: {
        SettingsBridge.revision // qmllint disable confusing-expression-statement
        return stored("library/view/playlist-tree", false)
    }
    property var collapsedGroups: ({})
    readonly property string mediaKind: section === "videos" ? "video" : section === "music" ? "audio" : ""
    // The open playlist `{ id, title }` of the "playlists" section; null lists them all.
    property var playlist: null
    // Network lists the playlists of streams (D-027), Playlists the others.
    readonly property bool inPlaylists: section === "playlists" || section === "network"
    readonly property var shelves: LibraryBridge.revision >= 0 ? JSON.parse(LibraryBridge.home()) : ({})
    // Current folder; "" lists the library folders themselves.
    property string folder
    property list<string> backStack
    property list<string> forwardStack
    // Library folder that contains `folder`.
    readonly property string root: LibraryBridge.revision >= 0 ? (LibraryBridge.roots().find(r => folder === r || folder.startsWith(r + "/")) ?? "") : ""
    // Name of a `SortOrder` of the index.
    property string sortOrder: stored("library/view/sort-order", "title")
    onSortOrderChanged: SettingsBridge.setValue("library/view/sort-order", JSON.stringify(sortOrder))
    listView: stored("library/view/list", false)
    onListViewChanged: SettingsBridge.setValue("library/view/list", JSON.stringify(listView))
    miniPlayerOnLeft: stored("library/mini-player/left", false)
    onMiniPlayerOnLeftChanged: SettingsBridge.setValue("library/mini-player/left", JSON.stringify(miniPlayerOnLeft))
    readonly property var sortOrders: [
        { order: "unwatched", label: qsTr("Unwatched First") },
        { order: "watched", label: qsTr("Watched First") },
        { order: "newest", label: qsTr("Newest First") },
        { order: "oldest", label: qsTr("Oldest First") },
        { order: "title", label: qsTr("Title A-Z") },
        { order: "title-desc", label: qsTr("Title Z-A") },
        { order: "artist", label: qsTr("Artist A-Z") },
        { order: "artist-desc", label: qsTr("Artist Z-A") },
        { order: "album", label: qsTr("Album A-Z") },
        { order: "album-desc", label: qsTr("Album Z-A") },
        { order: "track", label: qsTr("Track Number Ascending") },
        { order: "track-desc", label: qsTr("Track Number Descending") },
        { order: "title", label: qsTr("URI Ascending") },
        { order: "title-desc", label: qsTr("URI Descending") },
        { order: "disc", label: qsTr("Disc Number Ascending") },
        { order: "disc-desc", label: qsTr("Disc Number Descending") },
    ]
    readonly property var entries: {
        LibraryBridge.revision // qmllint disable confusing-expression-statement
        let found
        if (toolbar.searchText !== "")
            found = JSON.parse(LibraryBridge.search(toolbar.searchText, sortOrder))
        else if (inPlaylists)
            found = playlist ? (tree ? treeOf(JSON.parse(LibraryBridge.playlist(playlist.id))) : JSON.parse(LibraryBridge.playlist(playlist.id)))
                : JSON.parse(LibraryBridge.playlists()).filter(list => list.streams === (section === "network"))
        else if (section === "favorites")
            found = JSON.parse(LibraryBridge.favoriteItems())
        else if (section === "recent")
            found = JSON.parse(LibraryBridge.recent())
        else if (folder === "")
            found = LibraryBridge.roots().filter(path => holds(path, mediaKind)).map(path => ({ kind: "folder", path: path, title: name(path), progress: 0 }))
        else
            found = JSON.parse(LibraryBridge.folder(folder, sortOrder, mediaKind))
        found.forEach(entry => entry.playing = entry.path === PlayerBridge.path)
        return found
    }

    readonly property string sectionTitle: ({ videos: qsTr("Videos"), music: qsTr("Music"), network: qsTr("Network"), playlists: qsTr("Playlists"), favorites: qsTr("Favorites") })[section] ?? qsTr("Library")

    // Playlist entries under their folder, using the library's folder rows. A closed folder hides its files.
    function treeOf(items) {
        const groups = new Map()
        for (const item of items) {
            const folder = item.path.includes("://") ? "" : item.path.substring(0, item.path.lastIndexOf("/"))
            if (!groups.has(folder))
                groups.set(folder, [])
            groups.get(folder).push(item)
        }
        const out = []
        for (const [folder, files] of groups) {
            if (folder !== "")
                out.push({ kind: "folder", path: folder, title: name(folder), header: true, progress: 0 })
            if (folder === "" || !collapsedGroups[folder])
                files.forEach(file => out.push(file))
        }
        return out
    }

    signal playerRequested()
    signal playRequested(var paths)
    signal menuRequested()
    signal networkStreamRequested()
    // Asks for the "Add Subtitles" dialog: for the files of a folder, or for one file.
    signal tracksRequested(string kind, string target, string path)
    signal propertiesRequested(string path)
    // A read-only sheet (InfoDialog): its title and [{ title, rows: [[label, value], …] }].
    signal infoRequested(string heading, var sections)
    // Asks for the "new playlist" dialog, starting with these files.
    signal newPlaylistRequested(var files)
    // Asks for a new name for a playlist `{ id, title }`.
    signal renamePlaylistRequested(var playlist)
    // Asks before an action that cannot be undone (D-049); Main passes its dialog.
    property var confirm: (title, message, label, run) => run()

    // A value of the settings file, read once.
    function stored(key, fallback) {
        const text = SettingsBridge.value(key)
        return text === "" ? fallback : JSON.parse(text)
    }

    // The Privacy rows: no history at all, or none for paths holding one of the comma-separated words.
    function remembered(path) {
        const words = stored("privacy/history/never-remember-items-matching", "").toLowerCase().split(",")
            .map(word => word.trim()).filter(word => word !== "")
        return stored("privacy/history/save-recently-played-items", true) && !words.some(word => path.toLowerCase().includes(word))
    }

    // Whether a folder has media of a kind ("" for any) in or below it.
    function holds(path, kind) {
        return kind === "" || JSON.parse(LibraryBridge.folder(path, "title", kind)).length > 0
    }

    function name(path) {
        return LibrarySections.title(path)
    }

    // "Add" makes a playlist in the playlists section and adds a library folder elsewhere.
    function add() {
        if (section === "network")
            networkStreamRequested()
        else if (inPlaylists)
            newPlaylistRequested([])
        else if (libraryOn)
            folderDialog.open()
    }

    function playlistPaths(id) {
        return JSON.parse(LibraryBridge.playlist(id)).map(entry => entry.path)
    }

    function shuffled(list) {
        for (let i = list.length - 1; i > 0; i--) {
            const j = Math.floor(Math.random() * (i + 1));
            [list[i], list[j]] = [list[j], list[i]]
        }
        return list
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
        if (entry.header) {
            const next = Object.assign({}, collapsedGroups)
            next[entry.path] = !next[entry.path]
            collapsedGroups = next
            return
        }
        if (entry.kind === "playlist") {
            toolbar.searchText = ""
            section = entry.streams ? "network" : "playlists"
            playlist = entry
            return
        }
        if (entry.kind === "folder") {
            toolbar.searchText = ""
            if (!holds(entry.path, mediaKind) || ["home", "recent", "playlists", "network"].includes(section))
                section = holds(entry.path, "video") ? "videos" : "music"
            playlist = null
            show(entry.path)
            return
        }
        const media = siblings.filter(e => e.kind !== "folder")
        playRequested(media.slice(media.indexOf(entry)).map(e => e.path))
    }

    topBar.title: SettingsBridge.revision >= 0 && SettingsBridge.value("interface/window/show-the-file-name-in-the-title-bar") !== "false" && PlayerBridge.title
        || qsTr("VLC Media Player")
    topBar.fullscreen: view.Window.window.visibility === Window.FullScreen
    topBar.onMoveRequested: view.Window.window.startSystemMove()
    topBar.onMinimizeRequested: view.Window.window.showMinimized()
    topBar.onMaximizeRequested: view.Window.window.visibility === Window.Maximized ? view.Window.window.showNormal() : view.Window.window.showMaximized()
    topBar.onFullscreenRequested: view.Window.window.visibility === Window.FullScreen ? view.Window.window.showNormal() : view.Window.window.showFullScreen()
    topBar.onCloseRequested: view.Window.window.close()
    topBar.onMenuRequested: view.menuRequested()

    // "Use the media library" (on until the switch is turned off).
    readonly property bool libraryOn: {
        SettingsBridge.revision // qmllint disable confusing-expression-statement
        return stored("library/metadata-artwork/use-the-media-library", true)
    }
    onLibraryOnChanged: if (!libraryOn && (section === "home" || section === "favorites")) section = "videos"

    showHome: libraryOn && section === "home" && toolbar.searchText === ""
    home.watching: shelves.watching
    home.listening: shelves.listening
    home.favorites: shelves.favorites
    home.folders: shelves.folders
    home.onShelfRequested: shelf => shelf === "folders" ? sidebar.selected("videos") : shelf === "favorites" ? sidebar.selected("favorites") : undefined
    home.onActivated: entry => activate(entry, entry.kind === "audio" ? shelves.listening : [entry])

    sidebar.current: section
    sidebar.home: libraryOn
    sidebar.collapsed: stored("library/view/sidebar-collapsed", false)
    sidebar.onCollapseRequested: sidebar.collapsed = !sidebar.collapsed
    sidebar.onCollapsedChanged: SettingsBridge.setValue("library/view/sidebar-collapsed", JSON.stringify(sidebar.collapsed))
    sidebar.atRoot: showHome || section === "recent" || section === "favorites" || (inPlaylists ? !playlist : folder === "")
    sidebar.onSelected: name => {
        toolbar.searchText = ""
        section = name
        playlist = null
        if (name !== "home")
            show("")
    }
    sidebar.onAddRequested: add()

    toolbar.crumbs: showHome ? [qsTr("Home")] : inPlaylists ? [sectionTitle].concat(playlist ? [playlist.title] : []) : section === "recent" ? [qsTr("Recent")] : section === "favorites" ? [qsTr("Favorites")] : folder === "" ? [sectionTitle] : [sectionTitle, name(root)].concat(folder.substring(root.length).split("/").filter(part => part !== ""))
    toolbar.canGoBack: inPlaylists ? !!playlist : section !== "recent" && section !== "favorites" && backStack.length > 0
    toolbar.canGoForward: !inPlaylists && section !== "recent" && section !== "favorites" && forwardStack.length > 0
    toolbar.onBackRequested: {
        if (inPlaylists)
            playlist = null
        else
            [backStack, forwardStack] = step(backStack, forwardStack)
    }
    toolbar.onForwardRequested: [forwardStack, backStack] = step(forwardStack, backStack)
    toolbar.onCrumbSelected: index => {
        if (inPlaylists && index === 0)
            playlist = null
        else if (!inPlaylists && !showHome && section !== "recent")
            show(index === 0 ? "" : root + folder.substring(root.length).split("/").slice(0, index).join("/"))
    }
    toolbar.onAddRequested: add()
    toolbar.canAdd: !showHome && section !== "recent" && (libraryOn || inPlaylists || section === "network")
    toolbar.sorted: sortOrder !== "title"
    toolbar.onSortRequested: sortMenu.openAt(toolbar.mapToItem(view, toolbar.toolsRight - 413, 44))
    toolbar.onViewRequested: viewMenu.openAt(toolbar.mapToItem(view, toolbar.toolsRight - 369, 44))
    toolbar.onMoreRequested: folderMenu.openAt(toolbar.mapToItem(view, toolbar.width - 265, 44))
    onItemMenuRequested: (index, position) => {
        if (entries[index].kind === "folder") {
            folderCardMenu.folder = entries[index].path
            folderCardMenu.openAt(position)
            return
        }
        const menu = entries[index].kind === "playlist" ? playlistMenu : fileMenu
        menu.entry = entries[index]
        menu.index = index
        menu.openAt(position)
    }

    items: showHome ? shelves.watching.concat(shelves.listening, shelves.favorites, shelves.folders) : entries
    // The opening section is set once: a binding would also move the user when the shelves fill or empty later.
    Component.onCompleted: { // qmllint disable Plugin.BestPractices.imperative-completed-assignment
        AppContext.foldersToAdd().forEach(path => LibraryBridge.addFolder(path))
        if (libraryOn && shelves.watching.length + shelves.listening.length + shelves.favorites.length + shelves.folders.length > 0)
            section = "home"
    }
    onItemActivated: index => activate(entries[index], entries)

    OptionMenu {
        id: viewMenu

        options: [
            { label: qsTr("Grid View"), icon: "grid", checked: !view.listView },
            { label: qsTr("List View"), icon: "list", checked: view.listView },
        ].concat(view.playlist ? [{ label: qsTr("Tree"), icon: "folder", checked: view.tree }] : [])
        onChosen: index => index === 2
            ? SettingsBridge.setValue("library/view/playlist-tree", JSON.stringify(!view.tree))
            : view.listView = index === 1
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

    // A context menu for one library entry.
    component EntryMenu: OptionMenu {
        property var entry: ({})
        property int index: -1
    }

    // Figma `file context menu` 2404:13340; rows without an action wait for their feature.
    EntryMenu {
        id: fileMenu

        // D-048: the row shows a filled heart while the entry is a favorite.
        readonly property bool favorite: LibraryBridge.revision >= 0 && !!entry.path && LibraryBridge.isFavorite(entry.path)

        // Inside a playlist the menu ends with taking the entry out of it (D-018).
        readonly property var actions: [
            { label: qsTr("Play"), icon: "playback-twotone", run: () => view.activate(entry, view.entries) },
            { label: qsTr("Mark as Watched"), icon: "check-selected-twotone", run: () => LibraryBridge.markWatched(entry.path) },
            { label: qsTr("Favorite"), icon: favorite ? "favorite-active" : "favorite-twotone", run: () => LibraryBridge.setFavorite(entry.path, !favorite) },
            { label: qsTr("Stream"), icon: "streaming-twotone" },
            { label: qsTr("Convert"), icon: "swap-twotone" },
            { label: qsTr("Add to Queue"), icon: "queue-twotone", run: () => PlayerBridge.enqueue(entry.path) },
            { label: qsTr("Add to Playlist"), icon: "playlist-twotone", run: () => playlistPicker.openAt(Qt.point(fileMenu.x, fileMenu.y)) },
            { label: qsTr("Show in File Explorer"), icon: "folder-twotone", run: () => Qt.openUrlExternally("file://" + entry.path.substring(0, entry.path.lastIndexOf("/"))) },
            { label: qsTr("Go to Source"), icon: "arrow-right-twotone", run: entry.path?.startsWith("/") ? () => view.activate({ kind: "folder", path: entry.path.substring(0, entry.path.lastIndexOf("/")) }, []) : undefined },
            { label: qsTr("Add Subtitle Tracks"), icon: "subtitles-twotone", run: () => view.tracksRequested("subtitle", "file", entry.path) },
            { label: qsTr("Add Audio Tracks"), icon: "audio-twotone", run: () => view.tracksRequested("audio", "file", entry.path) },
            { label: qsTr("Properties & Metadata"), icon: "info-twotone", run: entry.path?.startsWith("/") ? () => view.propertiesRequested(entry.path) : undefined },
        ].concat(view.playlist ? [
            { label: qsTr("Move Up"), icon: "chevron-up", run: fileMenu.index > 0 ? () => LibraryBridge.movePlaylistItem(view.playlist.id, fileMenu.index, fileMenu.index - 1) : undefined },
            { label: qsTr("Move Down"), icon: "chevron-down", run: fileMenu.index >= 0 && fileMenu.index < view.entries.length - 1 ? () => LibraryBridge.movePlaylistItem(view.playlist.id, fileMenu.index, fileMenu.index + 1) : undefined },
            { label: qsTr("Remove from Playlist"), icon: "remove", run: () => LibraryBridge.removeFromPlaylist(view.playlist.id, fileMenu.index) },
        ] : [])

        options: actions.map(action => ({ label: action.label, icon: action.icon, enabled: !!action.run }))
        onChosen: index => actions[index].run()
    }

    // Not in Figma: where "Add to Playlist" asks which playlist, built from the same menu rows.
    OptionMenu {
        id: playlistPicker

        readonly property var lists: LibraryBridge.revision >= 0 ? JSON.parse(LibraryBridge.playlists()) : []

        options: lists.map(list => ({ label: list.title, icon: "playlist" })).concat([{ label: qsTr("New Playlist"), icon: "add" }])
        onChosen: index => index < lists.length ? LibraryBridge.addToPlaylist(lists[index].id, fileMenu.entry.path) : view.newPlaylistRequested([fileMenu.entry.path])
    }

    // Figma `playlist context menu` 2459:9389; rows without an action wait for their feature.
    EntryMenu {
        id: playlistMenu

        readonly property bool favorite: LibraryBridge.revision >= 0 && entry.id !== undefined && LibraryBridge.isPlaylistFavorite(entry.id)

        readonly property var actions: [
            { label: qsTr("Play"), icon: "playback-twotone", run: () => view.playRequested(view.playlistPaths(entry.id)) },
            { label: qsTr("Favorite"), icon: favorite ? "favorite-active" : "favorite-twotone", run: () => LibraryBridge.setPlaylistFavorite(entry.id, !favorite) },
            { label: qsTr("Shuffle"), icon: "shuffle-right-twotone", run: () => view.playRequested(view.shuffled(view.playlistPaths(entry.id))) },
            { label: qsTr("Export Playlist"), icon: "save-twotone", run: () => exportDialog.open() },
            { label: qsTr("Add to Queue"), icon: "queue-twotone", run: () => view.playlistPaths(entry.id).forEach(path => PlayerBridge.enqueue(path)) },
            { label: qsTr("Add Subtitle Tracks"), icon: "subtitles-twotone", run: () => view.tracksRequested("subtitle", "playlist", String(entry.id)) },
            { label: qsTr("Add Audio Tracks"), icon: "audio-twotone", run: () => view.tracksRequested("audio", "playlist", String(entry.id)) },
            { label: qsTr("Properties & Metadata"), icon: "info-twotone", run: () => view.showPlaylistInfo(entry) },
            // Rename and Delete are not in Figma (D-018).
            { label: qsTr("Rename"), icon: "edit", run: () => view.renamePlaylistRequested(entry) },
            { label: qsTr("Delete"), icon: "close", run: () => {
                const list = entry
                view.confirm(qsTr("Delete Playlist"), qsTr("Delete the playlist “%1”? Its files stay where they are.").arg(list.title),
                             qsTr("Delete"), () => LibraryBridge.deletePlaylist(list.id))
            } },
        ]

        options: actions.map(action => ({ label: action.label, icon: action.icon, enabled: !!action.run }))
        onChosen: index => actions[index].run()
    }

    function showPlaylistInfo(playlist) {
        const items = JSON.parse(LibraryBridge.playlist(playlist.id))
        const total = items.reduce((sum, item) => sum + (LibraryBridge.duration(item.path) || 0), 0)
        infoRequested(qsTr("Properties & Metadata"), [
            { title: playlist.title, rows: [
                [qsTr("Entries"), String(items.length)],
                [qsTr("Length"), total > 0 ? qsTr("%1 (known lengths)").arg(Clock.format(total)) : ""],
                [qsTr("Kind"), playlist.streams ? qsTr("Network streams") : qsTr("Files")],
            ] },
            { title: qsTr("Entries"), rows: items.map((item, i) => [String(i + 1), item.title]) },
        ])
    }

    function showFolderInfo(folder) {
        const summary = JSON.parse(LibraryBridge.folderSummary(folder))
        if (summary.error) {
            infoRequested(qsTr("Info"), [{ title: qsTr("Cannot read folder information"), rows: [[qsTr("Location"), folder]] }])
            return
        }
        infoRequested(qsTr("Info"), [
            { title: folder.substring(folder.lastIndexOf("/") + 1), rows: [
                [qsTr("Location"), folder],
                [qsTr("Videos"), String(summary.videos)],
                [qsTr("Songs"), String(summary.songs)],
                [qsTr("Folders"), String(summary.folders)],
                [qsTr("Length"), summary.duration > 0 ? qsTr("%1 (known lengths)").arg(Clock.format(summary.duration)) : ""],
            ] },
        ])
    }

    FolderMenu {
        id: folderMenu

        folder: view.folder
        scanning: view.libraryOn
        onAddFolderRequested: folderDialog.open()
        onAddFileRequested: addFileDialog.open()
        onTracksRequested: (kind, folder) => view.tracksRequested(kind, "folder", folder)
        onInfoRequested: folder => view.showFolderInfo(folder)
    }

    // The same menu for a folder card.
    FolderMenu {
        id: folderCardMenu

        scanning: view.libraryOn

        onAddFolderRequested: folderDialog.open()
        onAddFileRequested: addFileDialog.open()
        onTracksRequested: (kind, folder) => view.tracksRequested(kind, "folder", folder)
        onInfoRequested: folder => view.showFolderInfo(folder)
    }

    FileDialog {
        id: addFileDialog

        title: qsTr("Add a file to the library")
        fileMode: FileDialog.OpenFiles
        nameFilters: [qsTr("Media files") + " (*.mkv *.mp4 *.webm *.avi *.mov *.m4v *.mp3 *.flac *.m4a *.ogg *.opus *.wav)", qsTr("All files (*)")]
        onAccepted: selectedFiles.forEach(file => LibraryBridge.addFile(file))
    }

    FileDialog {
        id: exportDialog

        title: qsTr("Export Playlist")
        fileMode: FileDialog.SaveFile
        currentFolder: StandardPaths.writableLocation(StandardPaths.MusicLocation)
        defaultSuffix: "m3u8"
        nameFilters: [qsTr("Playlists (*.m3u8 *.m3u)")]
        onAccepted: LibraryBridge.exportPlaylist(playlistMenu.entry.id, selectedFile)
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
    miniPlayer.seekStep: {
        const text = SettingsBridge.revision >= 0 ? SettingsBridge.value("controls/skip-amounts/short-skip") : ""
        const seconds = parseFloat(text === "" ? "10" : JSON.parse(text)) || 10
        return PlayerBridge.duration > 0 ? seconds / PlayerBridge.duration : 0.05
    }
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
    miniPlayer.queue.onSortRequested: position => queueSortMenu.openAt(position)

    QueueSortMenu {
        id: queueSortMenu

        entries: view.miniPlayer.queue.entries
        onMoveRequested: (from, to) => PlayerBridge.moveQueued(from, to)
    }

    // Playback history: count each local file once per load, remember where it is, resume there.
    Connections {
        target: PlayerBridge

        property string counted

        // Files attached with "Add Subtitles" / "Add Audio Tracks"; the player skips those already loaded.
        function onFileLoaded() {
            const path = PlayerBridge.path
            if (path.startsWith("/")) {
                LibraryBridge.tracks(path, "subtitle").forEach(file => PlayerBridge.addSubtitle(file))
                LibraryBridge.tracks(path, "audio").forEach(file => PlayerBridge.addAudio(file))
            }
        }

        function onMediaChanged() {
            const path = PlayerBridge.path
            if (!path)
                return
            // Streams are remembered too (W-053). Tags and the file's folder only exist for a local path.
            if (path.startsWith("/") && PlayerBridge.music)
                LibraryBridge.saveTags(path, PlayerBridge.title, PlayerBridge.artist)
            if (path === counted)
                return
            counted = path
            if (!view.remembered(path))
                return
            const resumes = view.stored("privacy/history/remember-the-playback-position", true)
                && view.stored("playback/startup/continue-where-you-left-off", "Always") !== "Never"
            const resume = resumes ? LibraryBridge.resumePosition(path) : 0
            LibraryBridge.recordPlay(path)
            if (resume > 5)
                PlayerBridge.seek(resume)
        }
    }

    Timer {
        interval: 5000
        repeat: true
        running: !PlayerBridge.idle && !PlayerBridge.paused && PlayerBridge.duration > 0
        // Quietly while playing; the views refresh once playback pauses or stops.
        onTriggered: save(false)
        onRunningChanged: if (!running) save(true)
        function save(notify) {
            if (PlayerBridge.path && PlayerBridge.duration > 0 && view.remembered(PlayerBridge.path))
                LibraryBridge.saveProgress(PlayerBridge.path, PlayerBridge.position, PlayerBridge.duration, notify)
        }
    }
}
