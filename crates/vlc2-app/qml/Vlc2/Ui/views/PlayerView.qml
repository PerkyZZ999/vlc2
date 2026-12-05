import QtQuick
import QtQuick.Dialogs
import Vlc2.Ui
import Vlc2.Video
import vlc2_app
import "../settings/Equalizer.js" as Equalizer
import "../settings/SettingsOptions.js" as SettingsOptions
import "../player/Clock.js" as Clock
import "../player/Steps.js" as Steps
import "../player/Compressor.js" as Compressor
import "../library/LibrarySections.js" as LibrarySections

// The player screen bound to the playback engine, with its shortcuts.
PlayerScreen {
    id: view

    readonly property Window window: Window.window

    // mpv accepts media only once the video item has its render context.
    property bool videoReady: false
    // Files given on the command line, with the mpv options of `--start-time` and the like.
    property var pending: {
        const options = AppContext.startOptions()
        return AppContext.startMedia().map(url => options !== "" ? { url, options } : url)
    }
    // Another place to show the video in (the mini-player); null keeps it in this screen.
    property Item videoHost: null
    // Percent per press of the volume shortcuts.
    property real volumeStep: 5

    // Folder and file type ("png", "jpg", "webp") of snapshots.
    property string snapshotFolder
    property string snapshotFormat: "png"

    // Snapshot size "Same as video" (Video settings, the default): a local file's frame at
    // its own size, decoded apart since mpv's screenshot cannot read hardware-decoded
    // frames. Otherwise, or when that fails, the picture as shown at window size.
    function snapshot() {
        const prefix = setting("video/snapshots/file-name-prefix", "vlc2-")
        const file = setting("video/snapshots/number-files-sequentially", true)
            ? PlayerBridge.numberedSnapshot(snapshotFolder, prefix, snapshotFormat)
            : "%1/%2%3.%4".arg(snapshotFolder).arg(prefix).arg(Qt.formatDateTime(new Date(), "yyyy-MM-dd-HHmmss-zzz")).arg(snapshotFormat)
        if (setting("video/snapshots/size", "Same as video") === "Same as video" && PlayerBridge.path.startsWith("/")) {
            pendingSnapshot = file
            PlayerBridge.saveFrame(file)
        } else
            grabSnapshot(file)
    }
    property string pendingSnapshot

    // The picture as shown, at the window's size: for streams, or "Same as window".
    function grabSnapshot(file) {
        video.grabToImage(result => {
            if (result.saveToFile(file))
                view.snapshotSaved(file)
            else
                console.warn("cannot write", file)
        })
    }

    // "Show a preview after capture" (Video settings > Snapshots): the picture for two seconds.
    function snapshotSaved(file) {
        feedback(qsTr("Snapshot saved"))
        if (!setting("video/snapshots/show-a-preview-after-capture", true))
            return
        snapshotPreview.source = "file://" + file
        snapshotPreview.shown = true
        snapshotPreviewTimer.restart()
    }

    // The recording file, or "" (D-026): a local file is cut from the file between the positions
    // where recording started and stopped; a stream is written by mpv as it plays (`stream-record`).
    property string recording
    property string recordedPath
    property real recordedFrom
    property real recordedUntil
    property bool recordingCut

    function toggleRecording() {
        if (recording !== "") {
            if (recordingCut)
                PlayerBridge.saveClip(recordedPath, recordedFrom, recordedUntil, recording)
            else
                PlayerBridge.setOption("stream-record", "")
            recording = ""
            return
        }
        if (PlayerBridge.idle)
            return
        const folder = setting("recording/recording/save-recordings-to", "") || SettingsBridge.defaultMediaFolder()
        recordedPath = PlayerBridge.path
        recordedFrom = recordedUntil = PlayerBridge.position
        recordingCut = recordedPath.startsWith("/") && PlayerBridge.canClip()
        recording = "%1/vlc2-record-%2.mkv".arg(folder).arg(Qt.formatDateTime(new Date(), "yyyy-MM-dd-HHmmss"))
        if (!recordingCut)
            PlayerBridge.setOption("stream-record", recording)
    }

    Connections {
        target: PlayerBridge
        function onTimeChanged() {
            if (view.recording !== "" && PlayerBridge.path === view.recordedPath)
                view.recordedUntil = PlayerBridge.position
        }
        // A recording ends with its file.
        function onMediaChanged() {
            if (view.recording !== "" && PlayerBridge.path !== view.recordedPath)
                view.toggleRecording()
        }
        function onSnapshotChanged() {
            if (PlayerBridge.snapshot !== "")
                view.snapshotSaved(PlayerBridge.snapshot)
            else if (view.pendingSnapshot !== "")
                view.grabSnapshot(view.pendingSnapshot)
            view.pendingSnapshot = ""
        }
    }

    signal libraryRequested()
    signal folderInfoRequested(string folder)
    signal networkStreamRequested()
    signal menuRequested()
    signal settingsRequested()
    signal playlistsRequested()
    // Asks for the "new playlist" dialog.
    signal newPlaylistRequested()
    signal openMediaRequested()
    signal tracksRequested(string kind, string target, string path)
    // Properties & Metadata of the file playing (VLC 3's Media Information).
    signal propertiesRequested(string path)

    // Bars hidden in a window, as in fullscreen ("Hide UI").
    property bool hideUi: false

    function spelled(action) {
        return Hotkeys.of(action).split("+").join(" + ")
    }

    // Plays the first URL and queues the rest, as soon as the video item is ready; with
    // "Add to the playlist instead of replacing it" all of them join what is playing.
    function play(urls) {
        if (!videoReady) {
            pending = urls
            return
        }
        // XSPF playlists (VLC's own) open as their entries; mpv reads the other kinds itself.
        urls = urls.reduce((all, url) => all.concat(url.options ? [url] : JSON.parse(AppContext.expandPlaylist(url))), [])
        const adding = !PlayerBridge.idle && setting("library/opening-files/add-to-the-playlist-instead-of-replacing-it", false)
        // An entry may be `{url, options}`: mpv options for that file alone (a capture's sound).
        urls.forEach((url, i) => {
            const first = i === 0 && !adding
            if (url.options && first)
                PlayerBridge.openWith(url.url, url.options)
            else if (url.options)
                PlayerBridge.enqueueWith(url.url, url.options)
            else if (first)
                PlayerBridge.open(url)
            else
                PlayerBridge.enqueue(url)
        })
        if (!adding && !setting("playback/startup/start-playing-as-soon-as-a-file-opens", true))
            PlayerBridge.setPaused(true)
    }

    // Fullscreen goes to the screen "Open fullscreen on" names, or stays on the window's own.
    function toggleFullscreen() {
        if (view.window.visibility === Window.FullScreen) {
            view.window.showNormal()
            return
        }
        const name = setting("interface/window/open-fullscreen-on", "Current screen")
        const screen = Qt.application.screens.find(screen => screen.name === name)
        if (screen)
            view.window.screen = screen
        view.window.showFullScreen()
    }

    // A value of the settings file, or `fallback` while the row was never changed.
    function setting(key, fallback) {
        const text = SettingsBridge.revision >= 0 ? SettingsBridge.value(key) : ""
        return text === "" ? fallback : JSON.parse(text)
    }

    // What the mouse rows of the Controls settings can do on the video.
    function mouseAction(key, fallback) {
        const actions = {
            "Play / Pause": () => PlayerBridge.togglePause(),
            "Toggle fullscreen": () => view.toggleFullscreen(),
        }
        const action = actions[setting(key, fallback)]
        if (action)
            action()
    }

    // A skip amount of the Controls settings ("10 s"), or `fallback` seconds until it is set.
    function skip(key, fallback) {
        return parseFloat(setting(key, "")) || fallback
    }

    // `steps` wheel notches (up or right positive) as the row of `key` says.
    function wheelAction(key, fallback, steps) {
        if (setting("controls/mouse/reverse-scroll-direction", false))
            steps = -steps
        const action = setting(key, fallback)
        if (action === "Volume")
            PlayerBridge.setVolume(Math.max(0, Math.min(200, PlayerBridge.volume + steps * view.volumeStep)))
        else if (action === "Seek")
            PlayerBridge.seekBy(steps * skip("controls/skip-amounts/very-short-skip", 5))
    }

    // On-screen messages (Subtitles settings > On-screen messages): the file's name as a
    // video starts, and what a shortcut changed.
    property string trackFeedback

    function feedback(text) {
        if (setting("subtitles/on-screen-messages/show-feedback-for-shortcuts", true))
            PlayerBridge.showText(text, 1000)
    }

    function cycleTrack(kind) {
        trackFeedback = kind
        PlayerBridge.cycleTrack(kind)
    }

    Connections {
        target: PlayerBridge
        function onFileLoaded() {
            if (!PlayerBridge.music && view.setting("subtitles/on-screen-messages/show-filename-when-a-video-starts", true))
                PlayerBridge.showText(PlayerBridge.title || PlayerBridge.path.split("/").pop(), 1000)
            // "Bring VLC to the front when playback starts" (Interface settings); the desktop may only flash the task.
            const raise = view.setting("interface/playlist/bring-vlc-to-the-front-when-playback-starts", "Video")
            if (raise === "Always" || raise === "Video" && !PlayerBridge.music) {
                view.window.raise()
                view.window.requestActivate()
            }
            const popup = view.setting("interface/notifications-and-system-tray/show-a-popup-when-the-track-changew", "When minimized")
            if (popup === "Always" || popup === "When minimized" && view.window.visibility === Window.Minimized)
                PlayerBridge.notifyTrack()
        }
        // A cycled track is known once mpv reports the new selection.
        function onTracksChanged() {
            if (view.trackFeedback === "")
                return
            const kind = view.trackFeedback
            const track = JSON.parse(PlayerBridge.tracks || "[]").find(t => t.kind === kind && t.selected)
            const name = track ? track.title || qsTr("Track %1").arg(track.id) : qsTr("Off")
            view.feedback((kind === "audio" ? qsTr("Audio: %1") : qsTr("Subtitles: %1")).arg(name))
            view.trackFeedback = ""
        }
    }

    // "When playback finishes" (Playback settings): Quit closes the app once the last file of the queue ends.
    Connections {
        target: PlayerBridge
        function onStateChanged() {
            // `--play-and-exit` asks the same for this run.
            if (PlayerBridge.ended && (AppContext.playAndExit() || view.setting("playback/order/when-playback-finishes", "Stop") === "Quit"))
                view.window.close()
        }
    }

    // "Resize window to fit video" (Interface settings): the window takes the picture's size
    // plus the bars, scaled down to fit the screen, never below the window's minimum.
    Connections {
        target: PlayerBridge
        function onVideoSizeChanged() {
            const width = PlayerBridge.videoWidth, height = PlayerBridge.videoHeight
            if (width === 0 || height === 0 || PlayerBridge.music || view.window.visibility !== Window.Windowed
                    || view.setting("interface/window/resize-window-to-fit-video", "Never") !== "When a video starts")
                return
            const screen = view.window.screen
            const scale = Math.min(1, (screen.desktopAvailableWidth * 0.9 - view.chrome.width) / width,
                (screen.desktopAvailableHeight * 0.9 - view.chrome.height) / height)
            view.window.width = Math.max(view.window.minimumWidth, Math.round(width * scale + view.chrome.width))
            view.window.height = Math.max(view.window.minimumHeight, Math.round(height * scale + view.chrome.height))
        }
    }

    readonly property string autoHideControls: setting("interface/playback-controls/auto-hide-the-controls", "In fullscreen only")

    onContextMenuRequested: position => contextMenu.openAt(position)
    immersive: view.window.visibility === Window.FullScreen || hideUi || autoHideControls === "Always"
    autoHide: hideUi || autoHideControls !== "Never"
    music: PlayerBridge.music
    caption: PlayerBridge.artist ? PlayerBridge.title + " - " + PlayerBridge.artist : PlayerBridge.title
    topBar.title: setting("interface/window/show-the-file-name-in-the-title-bar", true) && PlayerBridge.title || qsTr("VLC Media Player")
    // "Show controls in fullscreen" off: the bars stay away in fullscreen, also on pointer moves.
    wakes: view.window.visibility !== Window.FullScreen || setting("interface/playback-controls/show-controls-in-fullscreen", true)
    // The slider runs from 10 % to 100 %.
    floatingOpacity: view.window.visibility === Window.FullScreen ? 0.1 + 0.9 * setting("interface/playlist/fullscreen-controls-opacity", 1) : 1
    failed: PlayerBridge.error ? PlayerBridge.title || PlayerBridge.path : ""
    failedReason: PlayerBridge.error
    topBar.fullscreen: view.window.visibility === Window.FullScreen
    topBar.onMoveRequested: view.window.startSystemMove()
    topBar.onMinimizeRequested: view.window.showMinimized()
    topBar.onMaximizeRequested: view.window.visibility === Window.Maximized ? view.window.showNormal() : view.window.showMaximized()
    topBar.onFullscreenRequested: toggleFullscreen()
    topBar.onCloseRequested: view.window.close()
    topBar.onSidebarRequested: browserOpen = !browserOpen

    // The library beside the player: where it is, then what it lists.
    property string browseSection: "videos"
    readonly property bool libraryOn: setting("library/metadata-artwork/use-the-media-library", true)
    onLibraryOnChanged: if (!libraryOn && browseSection === "home") showSection("videos")
    property string browseFolder
    // `{ id, title }` of the playlist open in the Playlists or Network section.
    property var browsePlaylist: null
    // Network lists the playlists of streams (D-027), Playlists the others.
    readonly property bool browseLists: browseSection === "playlists" || browseSection === "network"
    property list<string> browseBack
    property list<string> browseForward
    // Name of a `SortOrder` of the index.
    property string browseSort: "title"
    readonly property bool browseGrid: setting("library/browser/grid", false)
    readonly property bool playlistTree: setting("library/view/playlist-tree", false)
    property var browseCollapsed: ({})

    function treeOf(items) {
        const closed = browseCollapsed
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
                out.push({ kind: "folder", path: folder, title: LibrarySections.title(folder), header: true })
            if (folder === "" || !closed[folder])
                files.forEach(file => out.push(file))
        }
        return out
    }
    readonly property string browseKind: browseSection === "videos" ? "video" : browseSection === "music" ? "audio" : ""
    readonly property string browseRoot: LibraryBridge.revision >= 0 ? (LibraryBridge.roots().find(r => browseFolder === r || browseFolder.startsWith(r + "/")) ?? "") : ""
    readonly property var browseEntries: {
        // Re-evaluate when the library changes (a dependency, not a value).
        LibraryBridge.revision // qmllint disable confusing-expression-statement
        if (!browserOpen)
            return []
        const name = path => LibrarySections.title(path)
        if (browseLists) {
            const streams = browseSection === "network"
            if (!browsePlaylist)
                return [{ kind: "add", title: streams ? qsTr("Add Network Stream") : qsTr("Create playlist") }]
                    .concat(JSON.parse(LibraryBridge.playlists()).filter(list => list.streams === streams))
            const items = JSON.parse(LibraryBridge.playlist(browsePlaylist.id))
            return playlistTree ? treeOf(items) : items
        }
        if (browser.searching && browser.searchText !== "")
            return JSON.parse(LibraryBridge.search(browser.searchText, browseSort)).filter(entry => browseKind === "" || entry.kind === browseKind)
        if (browseSection === "recent")
            return JSON.parse(LibraryBridge.recent())
        if (browseSection === "favorites")
            return JSON.parse(LibraryBridge.favoriteItems())
        if (browseHome)
            return homeEntries(browseHome)
        const rows = browseFolder === ""
            ? LibraryBridge.roots().filter(path => browseKind === "" || JSON.parse(LibraryBridge.folder(path, "title", browseKind)).length > 0)
                .map(path => ({ kind: "folder", path: path, title: name(path) }))
            : JSON.parse(LibraryBridge.folder(browseFolder, browseSort, browseKind))
        return browseFolder === "" ? [{ kind: "add", title: qsTr("Add") }].concat(rows) : rows
    }

    // The compact Home of Figma's `sidebar` (variant "home", 1106:5633): a heading
    // over the first three entries of each shelf that has any.
    readonly property var homeShelves: [
        { shelf: "watching", title: qsTr("Continue Watching") },
        { shelf: "listening", title: qsTr("Listen Again") },
        { shelf: "favorites", title: qsTr("Favorites") },
        { shelf: "folders", title: qsTr("Frequently Visited Folders") },
        { shelf: "playlists", title: qsTr("Frequently Visited Playlists") },
        { shelf: "artists", title: qsTr("Frequently Listened Artists") },
        { shelf: "streams", title: qsTr("Latest Streams") },
    ]
    // Where a heading's chevron leads.
    readonly property var homeSections: ({ watching: "recent", listening: "music", folders: "videos", playlists: "playlists", artists: "music", streams: "network", favorites: "favorites" })
    readonly property var browseHome: LibraryBridge.revision >= 0 && browserOpen && browseSection === "home" && browseFolder === ""
        ? JSON.parse(LibraryBridge.home()) : null

    function homeEntries(home) {
        return homeShelves.filter(group => home[group.shelf].length > 0).map(group =>
            [{ kind: "heading", title: group.title, shelf: group.shelf }].concat(home[group.shelf].slice(0, 3).map(entry =>
                Object.assign({}, entry, { shelf: group.shelf, title: entry.subtitle ? entry.title + " - " + entry.subtitle : entry.title }))))
            .reduce((rows, group) => rows.concat(group), [])
    }

    function showSection(section) {
        browseSection = section
        browseFolder = ""
        browsePlaylist = null
        browseBack = []
        browseForward = []
    }

    function browseTo(folder) {
        browseBack = browseBack.concat([browseFolder])
        browseForward = []
        browseFolder = folder
    }

    browser.section: browseSection
    browser.atRoot: browseSection === "favorites" || (browseLists ? !browsePlaylist : browseFolder === "")
    browser.crumbs: {
        const title = ({ home: qsTr("Home"), videos: qsTr("Videos"), music: qsTr("Music"), network: qsTr("Network"), playlists: qsTr("Playlists"), recent: qsTr("Recent"), favorites: qsTr("Favorites") })[browseSection]
        if (browseLists)
            return browsePlaylist ? [title, browsePlaylist.title] : [title]
        if (browseFolder === "")
            return [title]
        const root = browseRoot
        return [title, LibrarySections.title(root)].concat(browseFolder.substring(root.length).split("/").filter(part => part !== ""))
    }
    browser.canGoBack: browseLists ? !!browsePlaylist : browseBack.length > 0
    browser.canGoForward: browseForward.length > 0
    browser.rows: browseEntries.map(entry => Object.assign({}, entry, { watched: entry.progress >= 1, thumbnail: entry.thumbnail || "" }))
    browser.onSectionRequested: section => showSection(section)
    browser.itemCount: browseHome && !(browser.searching && browser.searchText !== "") ? browseHome.count
        : browseEntries.filter(entry => entry.kind !== "add").length
    browser.onBackRequested: {
        if (browseLists) {
            browsePlaylist = null
            return
        }
        browseForward = [browseFolder].concat(browseForward)
        browseFolder = browseBack[browseBack.length - 1]
        browseBack = browseBack.slice(0, -1)
    }
    browser.onForwardRequested: {
        browseBack = browseBack.concat([browseFolder])
        browseFolder = browseForward[0]
        browseForward = browseForward.slice(1)
    }
    browser.sorted: browseSort !== "title"
    browser.onSortRequested: position => browseSortMenu.openAt(position)
    browser.onSearchRequested: {
        browser.searching = !browser.searching
        browser.searchText = ""
    }
    browser.onOpenRequested: view.libraryRequested()
    browser.onMoreRequested: position => browseFolderMenu.openAt(browserMenuPoint(position))
    browser.onViewRequested: position => browseViewMenu.openAt(browserMenuPoint(position))

    // The browser's menus open left of the button they come from, by the menu width less the button.
    function browserMenuPoint(position) {
        return Qt.point(position.x - 265 + 24, position.y)
    }
    browser.home: libraryOn
    browser.grid: browseGrid
    browser.onAddRequested: browseSection === "playlists" ? view.newPlaylistRequested() : browseSection === "network" ? view.networkStreamRequested() : libraryOn ? addFolder.open() : undefined
    browser.onRowActivated: index => {
        const entry = browseEntries[index]
        if (entry.header) {
            const next = Object.assign({}, browseCollapsed)
            next[entry.path] = !next[entry.path]
            browseCollapsed = next
        } else if (entry.kind === "heading")
            showSection(homeSections[entry.shelf])
        else if (entry.kind === "folder")
            browseTo(entry.path)
        else if (entry.kind === "playlist") {
            const section = entry.streams ? "network" : "playlists"
            if (browseSection !== section)
                showSection(section)
            browsePlaylist = entry
        } else if (entry.kind === "artist")
            play(JSON.parse(LibraryBridge.artist(entry.title)).map(e => e.path))
        else {
            const media = browseEntries.filter(e => (e.kind === "video" || e.kind === "audio") && e.shelf === entry.shelf)
            const at = media.indexOf(entry)
            play(media.slice(at).concat(media.slice(0, at)).map(e => e.path))
        }
    }

    // The sort orders of the library's own menu (Figma `Sorting Options` 856:2215) that apply here.
    OptionMenu {
        id: browseSortMenu

        readonly property var orders: [
            { order: "unwatched", label: qsTr("Unwatched First") },
            { order: "watched", label: qsTr("Watched First") },
            { order: "newest", label: qsTr("Newest First") },
            { order: "oldest", label: qsTr("Oldest First") },
            { order: "title", label: qsTr("Title A-Z") },
            { order: "title-desc", label: qsTr("Title Z-A") },
        ]

        options: orders.map(option => ({ label: option.label, checked: option.order === view.browseSort }))
        onChosen: index => view.browseSort = orders[index].order
    }

    FolderMenu {
        id: browseFolderMenu

        scanning: view.libraryOn

        folder: browseFolder
        onAddFolderRequested: addFolder.open()
        onAddFileRequested: addFileDialog.open()
        onTracksRequested: (kind, folder) => view.tracksRequested(kind, "folder", folder)
        onInfoRequested: folder => view.folderInfoRequested(folder)
    }

    // Figma `View Options` 858:3290; the browser beside the player has no grid in Figma.
    OptionMenu {
        id: browseViewMenu

        options: [
            { label: qsTr("Grid View"), icon: "grid", checked: view.browseGrid },
            { label: qsTr("List View"), icon: "list", checked: !view.browseGrid },
        ].concat(view.browsePlaylist ? [{ label: qsTr("Tree"), icon: "folder", checked: view.playlistTree }] : [])
        onChosen: index => index === 2
            ? SettingsBridge.setValue("library/view/playlist-tree", JSON.stringify(!view.playlistTree))
            : SettingsBridge.setValue("library/browser/grid", JSON.stringify(index === 0))
    }

    FolderDialog {
        id: addFolder

        title: qsTr("Add a folder to the library")
        onAccepted: LibraryBridge.addFolder(selectedFolder)
    }
    topBar.onMenuRequested: view.menuRequested()

    controls.position: PlayerBridge.position
    controls.duration: PlayerBridge.duration
    controls.playing: !PlayerBridge.paused && !PlayerBridge.idle
    controls.volume: PlayerBridge.volume
    controls.muted: PlayerBridge.muted
    controls.seekStep: view.skip("controls/skip-amounts/short-skip", 10)
    controls.volumeStep: view.volumeStep
    controls.peaks: JSON.parse(PlayerBridge.waveform || "[]")
    controls.waveformNote: PlayerBridge.waveformNote
    controls.subtitleTimeline: setting("player/playback/subtitle-timeline", false)
    controls.cues: JSON.parse(PlayerBridge.subtitleCues || "[]")
    controls.onSkipRequested: seconds => PlayerBridge.seekBy(seconds)
    controls.onPlayPauseRequested: PlayerBridge.togglePause()
    controls.onPreviousRequested: PlayerBridge.previous()
    controls.onNextRequested: PlayerBridge.next()
    controls.onSeekRequested: seconds => PlayerBridge.seek(seconds)
    controls.onVolumeRequested: percent => PlayerBridge.setVolume(percent)
    controls.onMuteRequested: PlayerBridge.setMuted(!PlayerBridge.muted)
    // "Show thumbnail while scrubbing", on as in Figma.
    controls.seekBar.previews: setting("playback/seeking/show-thumbnail-while-scrubbing", true)
    controls.seekBar.picture: PlayerBridge.scrubPicture

    Connections {
        target: view.controls.seekBar
        function onPreviewWanted(fraction) { PlayerBridge.wantScrubPicture(fraction) }
    }

    tracksPanel.tracks: JSON.parse(PlayerBridge.tracks || "[]")
    tracksPanel.audioDevices: JSON.parse(PlayerBridge.audioDevices || "[]")
    tracksPanel.onTrackSelected: (kind, id) => PlayerBridge.selectTrack(kind, id)
    tracksPanel.onSecondarySelected: id => PlayerBridge.setSecondarySubtitle(id)
    tracksPanel.onAudioDeviceSelected: name => PlayerBridge.setAudioDevice(name)
    tracksPanel.onAddSubtitleRequested: subtitleDialog.open()
    tracksPanel.onEditSubtitlesRequested: if (PlayerBridge.path.startsWith("/")) view.tracksRequested("subtitle", "file", PlayerBridge.path)

    // The queue; lengths come from the library once a file has been played.
    property bool queueShuffled: false
    property bool queueRepeating: false
    queuePanel.queue.entries: {
        LibraryBridge.revision
        return JSON.parse(PlayerBridge.queue || "[]").map(entry => Object.assign(entry, { duration: LibraryBridge.duration(entry.path) }))
    }
    queuePanel.queue.shuffled: queueShuffled
    queuePanel.queue.repeating: queueRepeating
    queuePanel.bookmarks.bookmarks: LibraryBridge.revision >= 0 && PlayerBridge.path ? JSON.parse(LibraryBridge.bookmarks(PlayerBridge.path)) : []
    queuePanel.bookmarks.onAddRequested: LibraryBridge.addBookmark(PlayerBridge.path, PlayerBridge.position, qsTr("%1 %2").arg(PlayerBridge.title).arg(queuePanel.bookmarks.bookmarks.length + 1))
    queuePanel.bookmarks.onRenameRequested: (id, title) => view.bookmarkRenameRequested(id, title)
    queuePanel.bookmarks.onRemoveRequested: id => LibraryBridge.removeBookmark(id)
    queuePanel.bookmarks.onChosen: position => PlayerBridge.seek(position)
    // What the panels' rows do, by key: `to` turns the row's value into mpv options,
    // `text` shows it in the row's field, `options` fill a dropdown, `next` is the value a tap moves to.
    // Rows with `stored` / `store` are settings of the settings window too: they show and change
    // the stored value, and `SettingsEffects` applies it.
    readonly property var panelRows: Object.assign({
        "audio/filters/2-pass": settingRow("audio/effects/two-pass"),
        "audio/filters/compressor": settingRow("audio/effects/compressor"),
        "audio/filters/spatializer": settingRow("audio/effects/spatial-audio"),
        "audio/filters/stereo-widener": settingRow("audio/effects/stereo-widening"),
        // Semitones, -12 to +12 across the slider.
        "audio/filters/adjust-pitch": Object.assign(settingRow("audio/effects/pitch-shift",
            text => (parseFloat(text) || 0) / 24 + 0.5, position => String(Math.round((position * 2 - 1) * 12))), { start: 0.5 }),
        "audio/filters/equalizer": {
            options: [qsTr("None")].concat(Object.keys(Equalizer.presets)),
            stored: () => setting("audio/effects/equalizer", false) ? setting(Equalizer.presetKey, "Flat") : qsTr("None"),
            store: choice => {
                SettingsBridge.setValue("audio/effects/equalizer", JSON.stringify(choice !== qsTr("None")))
                if (choice === qsTr("None"))
                    return
                SettingsBridge.setValue(Equalizer.presetKey, JSON.stringify(choice))
                for (const [key, level] of Equalizer.presetLevels(choice, Equalizer.labels()))
                    SettingsBridge.setValue(key, JSON.stringify(level))
            },
        },
        "audio/defaults/stereo-mode#2": Object.assign(settingRow("audio/stereo-mode"), {
            options: [qsTr("Stereo"), qsTr("Mono"), qsTr("Left"), qsTr("Right"), qsTr("Reverse")],
            start: qsTr("Stereo"),
        }),
        // The settings window's subtitle font and colours; a tap on a colour opens the colour dialog.
        "subtitle/appearance/subtitle-font": Object.assign(settingRow("subtitles/appearance/font"), { text: v => v }),
        "subtitle/appearance/text-color": Object.assign(settingRow("subtitles/appearance/text-color"), { text: v => v, color: true }),
        "subtitle/appearance/outline-color": Object.assign(settingRow("subtitles/appearance/outline-color"), { text: v => v, color: true }),
        // For this session; the settings' "Crop" is the default.
        "video/defaults/crop": { options: SettingsOptions.withRatios([qsTr("Default"), "16:9", "16:10", "4:3", "5:4", "1:1", "2.35:1", "2.39:1"], setting("video/snapshots/custom-crop-ratios", "")) },
        "video/defaults/hdr": {
            options: [qsTr("Auto"), qsTr("On"), qsTr("Off")],
            to: v => ({ "target-colorspace-hint": v === qsTr("On") ? "yes" : v === qsTr("Off") ? "no" : "auto" }),
        },
        // Streams opened through yt-dlp, as "Preferred video quality" in the settings.
        "video/defaults/resolution": {
            options: [qsTr("Best Available"), "2160p", "1440p", "1080p", "720p", "480p"],
            to: v => ({ "ytdl-format": v === qsTr("Best Available") ? "" : "bestvideo[height<=?%1]+bestaudio/best[height<=?%1]".arg(parseInt(v)) }),
        },
        "subtitle/synchronization/subtitle-track-delay": { start: 0.5, to: v => ({ "sub-delay": (v * 2 - 1) * 10 }), text: v => qsTr("%1 s").arg(((v * 2 - 1) * 10).toFixed(3)) },
        // Half to twice the speed, neutral in the middle (Figma's thumb sits at the start).
        "subtitle/synchronization/subtitle-speed": {
            start: 0.5, to: v => ({ "sub-speed": Math.pow(2, v * 2 - 1).toFixed(3) }), text: v => qsTr("%1 fps").arg(Math.pow(2, v * 2 - 1).toFixed(3)),
        },
        // Relative sizes follow the window, pixel sizes do not.
        "subtitle/appearance/size-values": { to: v => ({ "sub-scale-by-window": v === 1 ? "no" : "yes" }) },
        "audio/synchronization/audio-track-delay": { start: 0.5, to: v => ({ "audio-delay": (v * 2 - 1) * 10 }), text: v => qsTr("%1 s").arg(((v * 2 - 1) * 10).toFixed(3)) },
        // Figma's thumbs mark the neutral size and thickness.
        "subtitle/appearance/font-size": { to: v => ({ "sub-scale": v / 0.6023 }) },
        "subtitle/appearance/outline-thickness": { to: v => ({ "sub-outline-size": 3 * v / 0.6676 }) },
        // The settings' "Background" and "Background opacity": at 0 there is no box.
        "subtitle/appearance/background-opacity": {
            stored: () => {
                const choice = setting("subtitles/appearance/background", "None")
                return choice === "None" ? 0 : setting("subtitles/appearance/background-opacity", choice === "Opaque" ? 1 : 0.5)
            },
            store: opacity => {
                const choice = setting("subtitles/appearance/background", "None")
                SettingsBridge.setValue("subtitles/appearance/background-opacity", JSON.stringify(opacity))
                SettingsBridge.setValue("subtitles/appearance/background", JSON.stringify(opacity === 0 ? "None" : choice === "None" ? "Translucent" : choice))
            },
        },
        // Pixels above mpv's own 22 px margin under the subtitles; a tap raises them by 20, up to 100.
        "subtitle/appearance/subtitle-offset": {
            start: 0,
            next: v => (v + 20) % 120,
            to: v => ({ "sub-margin-y": 22 + v }),
            text: v => qsTr("%1px").arg(v),
        },
        "subtitle/appearance/embedded-sub-format": { start: true, to: on => ({ "sub-ass-override": on ? "scale" : "force" }) },
        "video/defaults/rotate": { start: 0, next: v => (v + 90) % 360, to: v => ({ "video-rotate": v }), text: v => qsTr("%1 deg").arg(v) },
        "video/defaults/zoom": {
            options: [qsTr("1:4 Quarter"), qsTr("1:2 Half"), qsTr("1:1 Original"), qsTr("2:1 Double")],
            to: v => ({ "video-zoom": [-2, -1, 0, 1][[qsTr("1:4 Quarter"), qsTr("1:2 Half"), qsTr("1:1 Original"), qsTr("2:1 Double")].indexOf(v)] }),
        },
        "video/defaults/aspect-ratio": {
            options: SettingsOptions.withRatios([qsTr("Default"), "16:9", "16:10", "4:3", "5:4", "1:1", "2.21:1", "2.35:1", "2.39:1"], setting("video/snapshots/custom-aspect-ratios", "")),
            to: v => ({ "video-aspect-override": v === qsTr("Default") ? "-1" : v }),
        },
        "video/essential/hue": settingRow("video/picture/hue"),
        "video/essential/brightness": settingRow("video/picture/brightness"),
        "video/essential/contrast": settingRow("video/picture/contrast"),
        "video/essential/saturation": settingRow("video/picture/saturation"),
        "video/essential/gamma": settingRow("video/picture/gamma"),
        "video/essential/sharpen-sigma": settingRow("video/effects/sharpen"),
        "video/overlay/text": Object.assign(settingRow("video/overlay/text"), { text: v => v || qsTr("None") }),
        "video/overlay/position": Object.assign(settingRow("video/overlay/position"), {
            options: [qsTr("Bottom"), qsTr("Center"), qsTr("Top")],
            start: qsTr("Bottom"),
        }),
        "video/advanced/denoise": Object.assign(settingRow("video/advanced/denoise"), { start: 0 }),
        "video/crop/top": { start: 0, next: v => (v || 0) + 8, text: v => qsTr("%1 px").arg(v || 0) },
        "video/crop/bottom": { start: 0, next: v => (v || 0) + 8, text: v => qsTr("%1 px").arg(v || 0) },
        "video/crop/left": { start: 0, next: v => (v || 0) + 8, text: v => qsTr("%1 px").arg(v || 0) },
        "video/crop/right": { start: 0, next: v => (v || 0) + 8, text: v => qsTr("%1 px").arg(v || 0) },
    }, sectionRows())

    // Equalizer bands and the compressor bars of the opened audio sections.
    function sectionRows() {
        const rows = {}
        for (const band of ["preamp", "60-hz", "170-hz", "310-hz", "600-hz", "1-khz", "3-khz", "6-khz", "12-khz", "14-khz", "16-khz"]) {
            const storedKey = Equalizer.prefix + band
            const row = settingRow(storedKey)
            const write = row.store
            row.store = value => {
                write(value)
                SettingsBridge.setValue("audio/effects/equalizer", JSON.stringify(true))
            }
            row.text = value => qsTr("%1 dB").arg(Equalizer.gain(value).toFixed(1))
            rows["audio/equalizer/" + band] = row
        }
        for (const band in Compressor.anchors) {
            const key = "audio/compressor/" + band
            const row = settingRow(key)
            const write = row.store
            row.store = value => {
                write(value)
                SettingsBridge.setValue("audio/effects/compressor", JSON.stringify(true))
            }
            row.text = value => Compressor.text(band, value)
            rows[key] = row
        }
        return rows
    }

    // A panel row that is the settings row `key`, with `read` / `write` between the stored and the shown value.
    function settingRow(key, read = v => v, write = v => v) {
        return {
            stored: () => { const value = setting(key, undefined); return value === undefined ? undefined : read(value) },
            store: value => SettingsBridge.setValue(key, JSON.stringify(write(value))),
        }
    }

    // What the panels' rows were set to in this session, by key.
    property var panelChoices: ({})
    settingsPanel.values: {
        SettingsBridge.revision
        const values = Object.assign({}, panelChoices)
        for (const key in panelRows) {
            const value = panelRows[key].stored?.() ?? panelChoices[key] ?? panelRows[key].start
            if (value !== undefined)
                values[key] = value
        }
        return values
    }
    signal presetSaveRequested(string kind)
    signal overlayTextRequested(string text)
    signal bookmarkRenameRequested(var id, string title)

    function presetBook(kind) {
        const book = setting("player/presets/" + kind, null)
        return book && typeof book === "object" ? book : {}
    }

    // `name` empty restores the panel's rows to their defaults.
    function applyPreset(kind, name) {
        const book = presetBook(kind)
        const chosen = name ? book[name] : null
        const keys = {}
        for (const saved of Object.values(book))
            for (const key in saved)
                keys[key] = true
        for (const key in keys) {
            const value = chosen ? chosen[key] : undefined
            if (value === undefined)
                SettingsBridge.removeValue(key)
            else if (panelRows[key]?.store)
                panelRows[key].store(value)
        }
    }

    function savePreset(kind, name) {
        const book = presetBook(kind)
        const values = {}
        for (const key in panelRows) {
            if (!key.startsWith(kind + "/"))
                continue
            const value = panelRows[key].stored?.() ?? panelChoices[key]
            if (value !== undefined)
                values[key] = value
        }
        book[name] = values
        SettingsBridge.setValue("player/presets/" + kind, JSON.stringify(book))
    }

    function applyEdgeCrop() {
        const edge = name => panelChoices["video/crop/" + name] || 0
        const top = edge("top"), bottom = edge("bottom"), left = edge("left"), right = edge("right")
        const width = PlayerBridge.videoWidth, height = PlayerBridge.videoHeight
        if (top + bottom + left + right === 0 || width < 2 || height < 2) {
            PlayerBridge.setOption("video-crop", "")
            return
        }
        PlayerBridge.setOption("video-crop", Math.max(2, width - left - right) + ":" + Math.max(2, height - top - bottom) + ":" + left + ":" + top)
    }

    settingsPanel.optionsOf: key => {
        if (!key.endsWith("/default-preset"))
            return panelRows[key]?.options ?? []
        return [qsTr("Default")].concat(Object.keys(presetBook(key.split("/")[0]))).concat([qsTr("Save preset…")])
    }
    settingsPanel.enabledOf: key => key !== "audio/defaults/stereo-mode" || !PlayerBridge.speakerTesting
    Connections {
        target: PlayerBridge
        function onSpeakerTestFinished(error) {
            if (error !== "")
                PlayerBridge.showText(qsTr("Speaker test failed: %1").arg(error), 5000)
        }
    }
    // Fields show their row's value; the track fields name the selected track.
    settingsPanel.textOf: (key, value) => {
        const show = panelRows[key]?.text
        if (show && value !== undefined)
            return show(value)
        const [kind, section, field] = key.split("/")
        if (section !== "defaults" || kind === "video")
            return undefined
        const track = tracksPanel.tracks.find(t => t.kind === kind && t.selected)
        if (field === kind + "-track")
            return track ? String(track.id) : qsTr("Off")
        if (field === kind + "-language")
            return track ? track.title : ""
        return undefined
    }
    // Figma's captions that stand for a value: the pitch and the subtitle background's opacity.
    settingsPanel.captionOf: text => {
        if (text.endsWith(" semitones"))
            return qsTr("%1 semitones").arg((parseFloat(setting("audio/effects/pitch-shift", "0")) || 0).toFixed(1))
        if (text === "0 %")
            return qsTr("%1 %").arg(Math.round(panelRows["subtitle/appearance/background-opacity"].stored() * 100))
        return undefined
    }
    settingsPanel.onChanged: (key, value) => {
        if (key.endsWith("/default-preset")) {
            const kind = key.split("/")[0]
            if (value === qsTr("Save preset…"))
                view.presetSaveRequested(kind)
            else
                view.applyPreset(kind, value === qsTr("Default") ? "" : value)
            return
        }
        if (key.startsWith("video/crop/") && !key.includes("link")) {
            const linked = panelChoices["video/crop/link"] !== false
            const updates = {}
            updates[key] = value
            if (linked && (key.endsWith("/top") || key.endsWith("/bottom"))) {
                updates["video/crop/top"] = value
                updates["video/crop/bottom"] = value
            }
            if (linked && (key.endsWith("/left") || key.endsWith("/right"))) {
                updates["video/crop/left"] = value
                updates["video/crop/right"] = value
            }
            panelChoices = Object.assign({}, panelChoices, updates)
            view.applyEdgeCrop()
            return
        }
        if (panelRows[key]?.store) {
            panelRows[key].store(value)
            return
        }
        panelChoices = Object.assign({}, panelChoices, { [key]: value })
        if (key === "video/defaults/crop") {
            // "Default" goes back to the settings' crop.
            const ratio = value === qsTr("Default") ? setting("video/framing/crop", "None") : value
            const [w, h] = ratio.split(":").map(Number)
            PlayerBridge.cropTo(w > 0 && h > 0 ? w / h : 0)
            return
        }
        if (key === "video/defaults/flip") {
            PlayerBridge.setFlip(["", "hflip", "vflip"][value])
            return
        }
        const row = panelRows[key]
        const options = row ? row.to(value) : {}
        for (const name in options)
            PlayerBridge.setOption(name, String(options[name]))
    }
    settingsPanel.onPressed: key => {
        const [kind, section, field] = key.split("/")
        if (key.endsWith("/open-advanced-settings"))
            view.settingsRequested()
        else if (key === "audio/defaults/stereo-mode") {
            PlayerBridge.showText(PlayerBridge.muted ? qsTr("Speaker test (muted)") : qsTr("Speaker test: left, then right"), 1800)
            PlayerBridge.testStereo()
        }
        // The track and language fields name the playing track; a tap moves to the next one.
        else if (section === "defaults" && (field === kind + "-track" || field === kind + "-language"))
            view.cycleTrack(kind)
        else if (key === "video/overlay/text")
            view.overlayTextRequested(setting("video/overlay/text", ""))
        else if (panelRows[key]?.color) {
            panelColorDialog.key = key
            panelColorDialog.selectedColor = settingsPanel.textOf(key, settingsPanel.values[key]) ?? "#FFFFFF"
            panelColorDialog.open()
        }
        else if (panelRows[key]?.next)
            settingsPanel.set(key, panelRows[key].next(settingsPanel.values[key]))
    }
    playbackPanel.onSpeedRequested: speed => {
        playbackPanel.speed = speed
        PlayerBridge.setOption("speed", String(speed))
    }
    playbackPanel.onReverseRequested: on => {
        playbackPanel.reverse = on
        PlayerBridge.setOption("play-direction", on ? "backward" : "forward")
    }
    playbackPanel.onStatisticsRequested: on => {
        playbackPanel.statistics = on
        PlayerBridge.showStatistics(on)
    }
    playbackPanel.onSleepTimerRequested: choice => playbackPanel.sleepTimer = choice
    playbackPanel.visualizer: setting("audio/visualization/visualizer", "Disabled")
    playbackPanel.onVisualizerRequested: choice => SettingsBridge.setValue("audio/visualization/visualizer", JSON.stringify(choice))
    playbackPanel.subtitleTimeline: controls.subtitleTimeline
    playbackPanel.onSubtitleTimelineRequested: on => SettingsBridge.setValue("player/playback/subtitle-timeline", JSON.stringify(on))

    // Pauses playback when the sleep timer runs out.
    Timer {
        readonly property int minutes: [0, 15, 30, 45, 60][view.playbackPanel.sleepTimers.indexOf(view.playbackPanel.sleepTimer)]

        interval: minutes * 60000
        running: minutes > 0
        onTriggered: {
            if (!PlayerBridge.paused)
                PlayerBridge.togglePause()
            view.playbackPanel.sleepTimer = view.playbackPanel.sleepTimers[0]
        }
    }

    queuePanel.chapters.chapters: JSON.parse(PlayerBridge.chapters || "[]")
    queuePanel.chapters.current: PlayerBridge.chapter
    queuePanel.chapters.onChosen: index => PlayerBridge.setChapter(index)
    queuePanel.queue.onPlayRequested: index => PlayerBridge.playQueued(index)
    queuePanel.queue.onRemoveRequested: index => PlayerBridge.removeQueued(index)
    queuePanel.queue.onMoveRequested: (from, to) => PlayerBridge.moveQueued(from, to)
    queuePanel.queue.onAddRequested: queueDialog.open()
    queuePanel.queue.onSortRequested: position => queueSortMenu.openAt(position)
    queuePanel.queue.onShuffleRequested: {
        queueShuffled = !queueShuffled
        PlayerBridge.shuffleQueue(queueShuffled)
    }
    queuePanel.queue.onRepeatRequested: {
        queueRepeating = !queueRepeating
        PlayerBridge.setOption("loop-playlist", queueRepeating ? "inf" : "no")
    }

    MpvVideoItem {
        id: video

        parent: view.videoHost ?? view.videoFrame
        anchors.fill: parent
        mpvHandle: PlayerBridge.handle()
        onReady: {
            // mpv's on-screen messages in the app's own font, which is bundled, not installed.
            const font = AppContext.fontUrl("Inter-Regular.ttf")
            if (font !== "") {
                PlayerBridge.setOption("osd-fonts-dir", font.replace("file://", "").replace(/\/[^/]*$/, ""))
                PlayerBridge.setOption("osd-font", Theme.fontFamily)
            }
            view.videoReady = true
            // "Collect playback statistics": the statistics overlay is open from the start (D-047).
            if (view.setting("general/diagnostics/collect-playback-statistics", false)) {
                view.playbackPanel.statistics = true
                PlayerBridge.showStatistics(true)
            }
            view.play(view.pending)
            if (AppContext.startFullscreen() && view.pending.length > 0)
                view.toggleFullscreen()
        }

        TapHandler {
            enabled: !view.videoHost
            gesturePolicy: TapHandler.ReleaseWithinBounds
            onTapped: view.panel !== "" ? view.panel = "" : view.mouseAction("controls/mouse/single-click-on-the-video", "Play / Pause")
            onDoubleTapped: view.mouseAction("controls/mouse/double-click-on-the-video", "Toggle fullscreen")
        }
        // A MouseArea, not a WheelHandler: a WheelHandler on the video item receives no wheel events.
        MouseArea {
            anchors.fill: parent
            enabled: !view.videoHost
            acceptedButtons: Qt.NoButton
            onWheel: event => {
                if (event.angleDelta.y !== 0)
                    view.wheelAction("controls/mouse/scroll-wheel", "Volume", event.angleDelta.y / 120)
                // Qt counts a scroll to the left as positive.
                if (event.angleDelta.x !== 0)
                    view.wheelAction("controls/mouse/horizontal-scroll", "Seek", -event.angleDelta.x / 120)
            }
        }
    }

    RoundRect {
        id: snapshotPreview

        property alias source: previewImage.source
        property bool shown: false

        // Beside the video rather than in it, so a grabbed snapshot never shows it.
        parent: video.parent
        anchors.top: video.top
        anchors.right: video.right
        anchors.margins: 16
        width: 248
        height: previewImage.height + 8
        radius: 8
        color: Theme.bgB2
        borderWidth: 1
        borderColor: Theme.dividerDim
        visible: opacity > 0
        opacity: shown ? 1 : 0
        scale: shown ? 1 : 0.96

        Behavior on opacity { NumberAnimation { duration: Theme.motionNormal; easing.type: Easing.OutCubic } }
        Behavior on scale { NumberAnimation { duration: Theme.motionNormal; easing.type: Easing.OutCubic } }

        Image {
            id: previewImage

            x: 4
            y: 4
            width: 240
            height: implicitWidth > 0 ? width * implicitHeight / implicitWidth : 135
            fillMode: Image.PreserveAspectFit
            sourceSize.width: 480
            cache: false
            asynchronous: true
        }
        Timer {
            id: snapshotPreviewTimer

            interval: 2000
            onTriggered: snapshotPreview.shown = false
        }
    }

    DropArea {
        anchors.fill: parent
        keys: ["text/uri-list"]
        onDropped: drop => view.play(drop.urls)
    }

    Shortcut { enabled: view.visible; sequence: Hotkeys.of("open_network"); onActivated: view.networkStreamRequested() }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("toggle_fullscreen"); onActivated: view.toggleFullscreen() }
    Shortcut {
        sequence: Hotkeys.of("exit_fullscreen")
        enabled: view.immersive || view.panel !== ""
        onActivated: {
            if (view.panel !== "")
                view.panel = ""
            else if (view.hideUi)
                view.hideUi = false
            else
                view.window.showNormal()
        }
    }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("hide_ui"); onActivated: view.hideUi = !view.hideUi }
    Shortcut { sequence: Hotkeys.of("quit"); onActivated: Qt.quit() }

    // Not in Figma: the queue's sort orders (its header's sort button).
    QueueSortMenu {
        id: queueSortMenu

        entries: view.queuePanel.queue.entries
        onMoveRequested: (from, to) => PlayerBridge.moveQueued(from, to)
    }

    // Figma `right-click menu` 6065:13616; rows without an action wait for their feature.
    OptionMenu {
        id: contextMenu

        readonly property var actions: [
            { label: PlayerBridge.paused ? qsTr("Play") : qsTr("Pause"), icon: "playback-twotone", shortcut: view.spelled("play_pause"), run: () => PlayerBridge.togglePause() },
            { label: qsTr("Stop"), icon: "stop-twotone", shortcut: view.spelled("stop"), run: () => PlayerBridge.stop() },
            { label: qsTr("Previous Item"), icon: "previous-twotone", shortcut: view.spelled("previous"), run: () => PlayerBridge.previous() },
            { label: qsTr("Next Item"), icon: "next-twotone", shortcut: view.spelled("next"), run: () => PlayerBridge.next() },
            { label: qsTr("Record"), icon: view.recording ? "record-active" : "record-twotone", shortcut: view.spelled("record"), run: () => view.toggleRecording() },
            { label: view.hideUi ? qsTr("Show UI") : qsTr("Hide UI"), icon: "ui", shortcut: view.spelled("hide_ui"), spaceBefore: 1, run: () => view.hideUi = !view.hideUi },
            { label: qsTr("Playback"), icon: "playback-selected-twotone", more: true, spaceBefore: 1, run: () => view.panel = "playback" },
            { label: qsTr("Video"), icon: "video-twotone", more: true, run: () => view.panel = "video" },
            { label: qsTr("Audio"), icon: "audio-twotone", more: true, run: () => view.panel = "audio" },
            { label: qsTr("Subtitle"), icon: "subtitles-twotone", more: true, run: () => view.panel = "subtitle" },
            { label: qsTr("More Settings"), icon: "settings-twotone", more: true, spaceBefore: 1, run: () => view.settingsRequested() },
            { label: qsTr("Playlist"), icon: "playlist-twotone", more: true, run: () => view.playlistsRequested() },
            { label: qsTr("Open Media"), icon: "file-twotone", more: true, run: () => view.openMediaRequested() },
            { label: qsTr("Quit VLC"), icon: "quit-twotone", shortcut: view.spelled("quit"), run: () => Qt.quit() },
        ]

        menuWidth: 292
        options: actions.map(action => Object.assign({ enabled: !!action.run }, action))
        onChosen: index => actions[index].run()
    }

    FileDialog {
        id: addFileDialog

        title: qsTr("Add a file to the library")
        fileMode: FileDialog.OpenFiles
        nameFilters: [qsTr("Media files") + " (*.mkv *.mp4 *.webm *.avi *.mov *.m4v *.mpg *.mpeg *.ts *.m2ts *.vob *.flv *.wmv *.3gp *.ogv"
                          + " *.mp3 *.flac *.m4a *.aac *.ogg *.oga *.opus *.wav *.wma *.aiff *.mka)",
                      qsTr("Playlists (*.m3u *.m3u8 *.pls *.xspf *.cue)"), qsTr("All files (*)")]
        onAccepted: selectedFiles.forEach(file => LibraryBridge.addFile(file))
    }

    FileDialog {
        id: queueDialog

        title: qsTr("Add to the queue")
        fileMode: FileDialog.OpenFiles
        onAccepted: selectedFiles.forEach(file => PlayerBridge.enqueue(file))
    }

    ColorDialog {
        id: panelColorDialog

        property string key

        title: qsTr("Subtitle color")
        onAccepted: view.panelRows[key].store(selectedColor.toString().toUpperCase())
    }

    FileDialog {
        id: subtitleDialog

        title: qsTr("Add subtitle file")
        nameFilters: [qsTr("Subtitles (*.srt *.ass *.ssa *.vtt *.sub *.idx *.sup)"), qsTr("All files (*)")]
        onAccepted: PlayerBridge.addSubtitle(selectedFile)
    }
    Shortcut { enabled: view.visible; sequences: [Hotkeys.of("show_time"), Hotkeys.of("show_controls")]; onActivated: view.wake() }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("play_pause"); onActivated: PlayerBridge.togglePause() }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("stop"); onActivated: PlayerBridge.stop() }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("next"); onActivated: PlayerBridge.next() }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("previous"); onActivated: PlayerBridge.previous() }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("frame_forward"); onActivated: PlayerBridge.frameStep(true) }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("frame_backward"); onActivated: PlayerBridge.frameStep(false) }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("cycle_subtitles"); onActivated: view.cycleTrack("subtitle") }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("cycle_audio"); onActivated: view.cycleTrack("audio") }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("toggle_queue"); onActivated: view.panel = view.panel === "queue" ? "" : "queue" }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("snapshot"); onActivated: view.snapshot() }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("record"); onActivated: view.toggleRecording() }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("seek_forward"); onActivated: view.seekWithFeedback(view.skip("controls/skip-amounts/short-skip", 10)) }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("seek_backward"); onActivated: view.seekWithFeedback(-view.skip("controls/skip-amounts/short-skip", 10)) }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("volume_up"); onActivated: view.volumeWithFeedback(PlayerBridge.volume + view.volumeStep) }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("volume_down"); onActivated: view.volumeWithFeedback(PlayerBridge.volume - view.volumeStep) }
    Shortcut {
        enabled: view.visible
        sequence: Hotkeys.of("mute")
        onActivated: {
            view.feedback(PlayerBridge.muted ? qsTr("Sound on") : qsTr("Muted"))
            PlayerBridge.setMuted(!PlayerBridge.muted)
        }
    }

    // VLC 3's other player hotkeys (D-065); the panels' rows change with them.
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("jump_very_short_forward"); onActivated: view.seekWithFeedback(view.skip("controls/skip-amounts/very-short-skip", 3)) }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("jump_very_short_backward"); onActivated: view.seekWithFeedback(-view.skip("controls/skip-amounts/very-short-skip", 3)) }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("jump_medium_forward"); onActivated: view.seekWithFeedback(view.skip("controls/skip-amounts/medium-skip", 60)) }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("jump_medium_backward"); onActivated: view.seekWithFeedback(-view.skip("controls/skip-amounts/medium-skip", 60)) }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("jump_long_forward"); onActivated: view.seekWithFeedback(view.skip("controls/skip-amounts/long-skip", 300)) }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("jump_long_backward"); onActivated: view.seekWithFeedback(-view.skip("controls/skip-amounts/long-skip", 300)) }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("faster"); onActivated: view.speedWithFeedback(Steps.stepSpeed(view.playbackPanel.speed, 1)) }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("slower"); onActivated: view.speedWithFeedback(Steps.stepSpeed(view.playbackPanel.speed, -1)) }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("normal_speed"); onActivated: view.speedWithFeedback(1) }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("audio_delay_up"); onActivated: view.delayWithFeedback("audio/synchronization/audio-track-delay", 0.05, qsTr("Audio delay %1 ms")) }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("audio_delay_down"); onActivated: view.delayWithFeedback("audio/synchronization/audio-track-delay", -0.05, qsTr("Audio delay %1 ms")) }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("subtitle_delay_up"); onActivated: view.delayWithFeedback("subtitle/synchronization/subtitle-track-delay", 0.05, qsTr("Subtitle delay %1 ms")) }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("subtitle_delay_down"); onActivated: view.delayWithFeedback("subtitle/synchronization/subtitle-track-delay", -0.05, qsTr("Subtitle delay %1 ms")) }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("cycle_aspect_ratio"); onActivated: view.cycleRow("video/defaults/aspect-ratio", qsTr("Default"), qsTr("Aspect ratio: %1")) }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("cycle_crop"); onActivated: view.cycleRow("video/defaults/crop", qsTr("Default"), qsTr("Crop: %1")) }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("cycle_zoom"); onActivated: view.cycleRow("video/defaults/zoom", qsTr("1:1 Original"), qsTr("Zoom: %1")) }
    Shortcut {
        enabled: view.visible
        sequence: Hotkeys.of("toggle_deinterlace")
        onActivated: {
            const on = view.setting("video/deinterlacing/deinterlacing", "Automatic") === "Off"
            SettingsBridge.setValue("video/deinterlacing/deinterlacing", JSON.stringify(on ? "On" : "Off"))
            view.feedback(on ? qsTr("Deinterlacing on") : qsTr("Deinterlacing off"))
        }
    }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("ab_loop"); onActivated: view.stepAbLoop() }
    Shortcut { enabled: view.visible; sequence: Hotkeys.of("go_to_time"); onActivated: view.controls.editTime() }
    Shortcut { enabled: view.visible && !PlayerBridge.idle; sequence: Hotkeys.of("media_information"); onActivated: view.propertiesRequested(PlayerBridge.path) }

    function speedWithFeedback(speed) {
        view.playbackPanel.speedRequested(speed)
        feedback(qsTr("Speed %1x").arg(speed))
    }

    // Moves a delay row of the panels by `seconds`, as its slider would.
    function delayWithFeedback(key, seconds, text) {
        const position = Steps.delayPosition(settingsPanel.values[key] ?? 0.5, seconds)
        settingsPanel.set(key, position)
        feedback(text.arg(Math.round(Steps.delaySeconds(position) * 1000)))
    }

    // The next choice of a panel dropdown, as picking it there would.
    function cycleRow(key, initial, text) {
        const choice = Steps.nextOption(panelRows[key].options, settingsPanel.values[key] ?? initial)
        settingsPanel.set(key, choice)
        feedback(text.arg(choice))
    }

    // A-B loop: the first press marks A, the second B, the third ends the loop.
    property int abMarks: 0
    function stepAbLoop() {
        const position = String(PlayerBridge.position)
        if (abMarks === 0) {
            PlayerBridge.setOption("ab-loop-a", position)
            feedback(qsTr("Loop from %1").arg(Clock.format(PlayerBridge.position)))
        } else if (abMarks === 1) {
            PlayerBridge.setOption("ab-loop-b", position)
            feedback(qsTr("Loop to %1").arg(Clock.format(PlayerBridge.position)))
        } else {
            PlayerBridge.setOption("ab-loop-a", "no")
            PlayerBridge.setOption("ab-loop-b", "no")
            feedback(qsTr("Loop off"))
        }
        abMarks = (abMarks + 1) % 3
    }
    // mpv keeps A and B for the next file; VLC 3 ends the loop with the file.
    Connections {
        target: PlayerBridge
        function onFileLoaded() {
            if (view.abMarks === 0)
                return
            PlayerBridge.setOption("ab-loop-a", "no")
            PlayerBridge.setOption("ab-loop-b", "no")
            view.abMarks = 0
        }
    }

    function seekWithFeedback(seconds) {
        PlayerBridge.seekBy(seconds)
        feedback("%1 / %2".arg(Clock.format(Math.max(0, Math.min(PlayerBridge.duration, PlayerBridge.position + seconds)))).arg(Clock.format(PlayerBridge.duration)))
    }

    function volumeWithFeedback(percent) {
        const level = Math.max(0, Math.min(200, percent))
        PlayerBridge.setVolume(level)
        feedback(qsTr("Volume %1 %").arg(Math.round(level)))
    }
}
