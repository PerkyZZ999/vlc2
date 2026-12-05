pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Dialogs
import Qt.labs.platform as Platform
import Vlc2.Ui
import vlc2_app
import "primitives/Reveal.js" as Reveal
import "views/WindowSize.js" as WindowSize

ApplicationWindow {
    id: appWindow
    onActiveFocusItemChanged: Reveal.reveal(activeFocusItem)

    readonly property string scene: AppContext.scene()
    readonly property string screenshotPath: AppContext.screenshotPath()

    // "Show confirmation and error dialogs" (D-049): off runs the action at once.
    readonly property bool asks: {
        if (SettingsBridge.revision < 0)
            return false
        return effects.stored("general/startup/show-confirmation-and-error-dialogs", false)
    }

    function confirm(title, message, label, run) {
        if (!asks || scene) {
            run()
            return
        }
        confirmDialog.question(title, message, label, run)
    }

    function report(title, message) {
        if (asks && !scene)
            confirmDialog.question(title, message, "", null)
    }

    readonly property string playError: PlayerBridge.error
    onPlayErrorChanged: if (playError !== "")
        report(qsTr("Cannot play the file"), qsTr("“%1” could not be opened.").arg(PlayerBridge.title || PlayerBridge.path))

    // "Remember window size and position" (Wayland leaves the position to the compositor).
    readonly property bool remembersSize: !scene && effects.stored("interface/window/remember-window-size-and-position", true)

    width: scene ? Math.max(1, sceneLoader.implicitWidth) : remembersSize ? effects.stored("interface/window/last-width", 1280) : 1280
    height: scene ? Math.max(1, sceneLoader.implicitHeight) : remembersSize ? effects.stored("interface/window/last-height", 720) : 720
    onClosing: {
        if (!remembersSize || visibility !== Window.Windowed)
            return
        SettingsBridge.setValue("interface/window/last-width", JSON.stringify(width))
        SettingsBridge.setValue("interface/window/last-height", JSON.stringify(height))
    }
    minimumWidth: scene ? 0 : 960
    minimumHeight: scene ? 0 : 660
    // "Start in compact mode": once, so a later resize is kept until the next launch.
    Component.onCompleted: {
        if (!scene)
            AppContext.listen()
        const size = WindowSize.opened(!scene && effects.stored("interface/playback-controls/start-in-compact-mode", false), minimumWidth, minimumHeight)
        if (!size)
            return
        width = size.width
        height = size.height
    }
    // "Show a system tray icon" / "Start minimized to the tray" (D-050): hidden at
    // start only while the tray icon is there to bring the window back.
    readonly property bool trayOn: {
        if (SettingsBridge.revision < 0)
            return false
        return !scene && effects.stored("interface/notifications-and-system-tray/show-a-system-tray-icon", true)
    }
    readonly property bool startsHidden: trayOn && tray.available && effects.stored("interface/notifications-and-system-tray/start-minimized-to-the-tray", false)

    function raiseWindow() {
        show()
        raise()
        requestActivate()
    }

    visible: !startsHidden
    flags: scene ? Qt.Window : Qt.Window | Qt.FramelessWindowHint
    color: scene ? "transparent" : Theme.bgA3
    title: PlayerBridge.title ? PlayerBridge.title + " - VLC" : "VLC"

    SettingsEffects { id: effects }

    // General settings: Dark, Light or System, and the accent preset. Scenes keep Figma's look.
    readonly property int themeChoice: scene ? 0 : effects.stored("general/appearance/theme", 0)
    Binding {
        target: Theme
        property: "dark"
        value: !AppContext.lightTheme() && AppContext.sceneVariant() !== "light" && (appWindow.themeChoice === 2 ? Qt.styleHints.colorScheme !== Qt.Light : appWindow.themeChoice === 0)
    }
    Binding {
        target: Theme
        property: "accent"
        when: !appWindow.scene
        value: appWindow.scene ? 0 : effects.stored("general/appearance/accent-color", 0)
    }
    Shortcut {
        enabled: !appWindow.scene
        sequence: Hotkeys.of("open_settings")
        onActivated: settingsDialog.show()
    }

    signal playRequested(var urls)
    signal recentRequested()

    // "Ctrl+O" as the menus write it: "Ctrl + O".
    function spelled(action) {
        return Hotkeys.of(action).split("+").join(" + ")
    }

    // Figma `menu` 6062:13354, behind the title bar's "more" button; rows without an action wait for their feature.
    OptionMenu {
        id: appMenu

        readonly property var actions: [
            { label: qsTr("Open File(s)"), icon: "file-twotone", shortcut: appWindow.spelled("open_file"), run: () => openFiles.open() },
            { label: qsTr("Open Folder"), icon: "folder-twotone", shortcut: appWindow.spelled("open_folder"), run: () => openFolder.open() },
            { label: qsTr("Open Network Stream"), icon: "streaming-twotone", shortcut: appWindow.spelled("open_network"), run: () => networkDialog.show() },
            { label: qsTr("Open Disc"), icon: "disc-twotone", shortcut: "Ctrl + D", run: () => discDialog.show() },
            { label: qsTr("Open Capture Device"), icon: "capture-device-twotone", shortcut: "Ctrl + C", run: () => captureDialog.show() },
            { label: qsTr("Convert"), icon: "swap-twotone", shortcut: "Ctrl + R" },
            { label: qsTr("Open Recent"), icon: "recent-twotone", more: true, run: () => appWindow.openSubmenu(recentMenu, 6) },
            { label: qsTr("Profile (%1)").arg(appWindow.profile), icon: "profile-twotone", more: true, spaceBefore: 1, run: () => appWindow.openSubmenu(profileMenu, 7) },
            { label: qsTr("Keyboard Shortcuts"), icon: "hotkeys-twotone", run: () => shortcutsDialog.show() },
            { label: qsTr("Customize Player"), icon: "paint-twotone" },
            { label: qsTr("Settings"), icon: "settings-twotone", shortcut: appWindow.spelled("open_settings"), run: () => settingsDialog.show() },
            { label: qsTr("About VLC"), icon: "info-twotone", shortcut: "Shift + F1", run: () => appWindow.showAbout() },
        ]

        menuWidth: 375
        options: actions.map(action => Object.assign({ enabled: !!action.run }, action))
        onChosen: index => actions[index].run()
    }

    readonly property string profile: SettingsBridge.revision >= 0 ? SettingsBridge.profile() : ""

    // Opens a submenu beside row `row` of the app menu, its first row level with it (Figma "Profiles" 6648:20666).
    function openSubmenu(menu, row) {
        menu.openAt(Qt.point(appMenu.x + 386, appMenu.y + appMenu.rowTop(row) - 4))
    }

    // Figma "Profiles" (6648:20666): the profiles, the current one ticked, then "New".
    OptionMenu {
        id: profileMenu

        readonly property list<string> names: SettingsBridge.revision >= 0 ? SettingsBridge.profileNames() : []

        options: names.map(name => ({ label: name, icon: name === appWindow.profile ? "check-active" : "" }))
            .concat([
                { label: qsTr("New"), icon: "add", spaceBefore: 1 },
                { label: qsTr("Rename"), icon: "edit" },
                { label: qsTr("Delete"), icon: "remove", enabled: names.length > 1 },
            ])
        onChosen: index => {
            if (index < names.length)
                SettingsBridge.switchProfile(names[index])
            else if (index === names.length)
                nameDialog.ask(qsTr("New Profile"), qsTr("Profile Name"), "", name => SettingsBridge.newProfile(name))
            else if (index === names.length + 1)
                nameDialog.ask(qsTr("Rename Profile"), qsTr("Profile Name"), appWindow.profile, name => SettingsBridge.renameProfile(name))
            else
                SettingsBridge.deleteProfile()
        }
    }

    // Not in Figma: the "Open Recent" submenu, built from the same rows. The last
    // files played, then the Recent section of the library.
    OptionMenu {
        id: recentMenu

        readonly property var files: LibraryBridge.revision >= 0 ? JSON.parse(LibraryBridge.recent()).slice(0, 10) : []

        options: files.map(file => ({ label: file.title, icon: file.kind === "audio" ? "music" : "video" }))
            .concat([{ label: qsTr("Show All"), icon: "recent", spaceBefore: files.length > 0 ? 1 : 0 }])
        onChosen: index => index < files.length ? appWindow.play([files[index].path]) : appWindow.recentRequested()
    }

    FileDialog {
        id: openFiles

        title: qsTr("Open files")
        fileMode: FileDialog.OpenFiles
        onAccepted: appWindow.play(selectedFiles)
    }
    FolderDialog {
        id: openFolder

        title: qsTr("Open a folder")
        onAccepted: {
            LibraryBridge.addFolder(selectedFolder)
            appWindow.view = "library"
        }
    }
    Shortcut { enabled: !appWindow.scene; sequence: Hotkeys.of("open_file"); onActivated: openFiles.open() }
    Shortcut { enabled: !appWindow.scene; sequence: Hotkeys.of("open_folder"); onActivated: openFolder.open() }
    Shortcut { enabled: !appWindow.scene; sequence: Hotkeys.of("toggle_library"); onActivated: appWindow.view = appWindow.view === "library" ? "player" : "library" }
    Shortcut { enabled: !appWindow.scene; sequence: "Shift+F1"; onActivated: appWindow.showAbout() }

    // "Only allow one VLC window": a later launch's files play here, and the window comes forward.
    Connections {
        target: AppContext
        function onFilesHanded(media) {
            const urls = JSON.parse(media).map(item => item.includes("://") ? item : "file://" + item)
            if (urls.length > 0)
                appWindow.play(urls)
            appWindow.raise()
            appWindow.requestActivate()
        }
    }

    // The desktop's media controls (MPRIS): open a file, bring the window up, quit.
    Connections {
        target: PlayerBridge
        function onOpenRequested(url) { appWindow.play([url]) }
        function onRaiseRequested() { appWindow.raiseWindow() }
        function onQuitRequested() { Qt.quit() }
    }

    // Shows the player and plays `urls` there.
    function play(urls) {
        view = "player"
        playRequested(urls)
    }

    // Opens Add Subtitles or Add Audio Tracks (`kind` "subtitle" / "audio") for a file,
    // a folder, or a playlist (`target` "file" / "folder" / "playlist"; a playlist's `path` is its id).
    function editTracks(kind, target, path) {
        subtitlesDialog.kind = kind
        subtitlesDialog.target = target
        subtitlesDialog.path = path
        subtitlesDialog.filePath = ""
        subtitlesDialog.folderPath = ""
        subtitlesDialog.playlistId = ""
        if (target === "playlist") {
            subtitlesDialog.playlistId = path
            const items = JSON.parse(LibraryBridge.playlist(Number(path)) || "[]")
            const local = items.find(item => item.path.startsWith("/"))
            subtitlesDialog.source = local ? local.path.substring(0, local.path.lastIndexOf("/")) : ""
            subtitlesDialog.folderPath = subtitlesDialog.source
        } else if (target === "folder") {
            subtitlesDialog.source = path
            subtitlesDialog.folderPath = path
        } else {
            subtitlesDialog.filePath = path
            subtitlesDialog.source = path.substring(0, path.lastIndexOf("/"))
            subtitlesDialog.folderPath = subtitlesDialog.source
            subtitlesDialog.playlistId = LibraryBridge.playlistFor(path)
        }
        subtitlesDialog.show()
    }

    property string linkRequest: ""

    // "From Link ...": keep the prompt responsive until the download completes.
    function attachLink(url) {
        if (nameDialog.busy)
            return
        nameDialog.busy = true
        nameDialog.note = qsTr("Downloading…")
        nameDialog.height = 318
        linkRequest = LibraryBridge.attachLink(url, subtitlesDialog.target, subtitlesDialog.path, subtitlesDialog.kind)
    }

    Connections {
        target: LibraryBridge
        function onLinkFinished(request, result) {
            if (request !== appWindow.linkRequest)
                return
            appWindow.linkRequest = ""
            nameDialog.busy = false
            const info = JSON.parse(result)
            if (info.error)
                nameDialog.note = info.error
            else {
                const form = subtitlesLoader.item as SubtitlesForm
                if (form)
                    form.ticks = Object.assign({}, form.ticks, { [info.file]: true })
                nameDialog.close()
            }
        }
    }

    // The add-subtitles form, with the ticks changed in this dialog: path -> attached.
    component SubtitlesForm: AddSubtitles {
        property var ticks: ({})
    }

    // "player" or "library"
    property string view: AppContext.startMedia().length > 0 ? "player" : "library"

    Loader {
        anchors.fill: parent
        active: !appWindow.scene
        sourceComponent: Item {
            PlayerView {
                id: playerView

                anchors.fill: parent
                visible: appWindow.view === "player"
                videoHost: libraryView.miniPlayer.visible ? libraryView.miniPlayer.videoSlot : null
                volumeStep: Math.max(1, Number(effects.stored("audio/volume/volume-step", 5)) || 5)
                // The "Hide after" slider runs from 0 to 10 s.
                hideDelay: Math.max(500, effects.stored("interface/playback-controls/hide-after", 0.3) * 10000)
                snapshotFolder: effects.stored("video/snapshots/save-to", "") || SettingsBridge.picturesFolder()
                snapshotFormat: ({ JPEG: "jpg", WebP: "webp" })[effects.stored("video/snapshots/format", "PNG")] ?? "png"
                onVideoReadyChanged: effects.apply()
                onPresetSaveRequested: kind => nameDialog.ask(qsTr("Save Preset"), qsTr("Preset Name"), "", name => playerView.savePreset(kind, name))
                onOverlayTextRequested: text => nameDialog.ask(qsTr("On-screen text"), qsTr("Text"), text, name => SettingsBridge.setValue("video/overlay/text", JSON.stringify(name)))
                onBookmarkRenameRequested: (id, title) => nameDialog.ask(qsTr("Rename Bookmark"), qsTr("Bookmark Name"), title, name => LibraryBridge.renameBookmark(id, name))

                // "Start videos in fullscreen": once per file.
                Connections {
                    target: PlayerBridge

                    property string started

                    function onMediaChanged() {
                        if (PlayerBridge.path === started || PlayerBridge.music || PlayerBridge.idle)
                            return
                        started = PlayerBridge.path
                        if (effects.stored("video/output/start-videos-in-fullscreen", false) && appWindow.view === "player")
                            appWindow.showFullScreen()
                    }
                }
                onLibraryRequested: appWindow.view = "library"
                onFolderInfoRequested: folder => libraryView.showFolderInfo(folder)
                onTracksRequested: (kind, target, path) => appWindow.editTracks(kind, target, path)
                onSettingsRequested: settingsDialog.show()
                onPropertiesRequested: path => {
                    LibraryBridge.requestProperties(path)
                    propertiesDialog.show()
                }
                onOpenMediaRequested: openFiles.open()
                onNewPlaylistRequested: {
                    playlistDialog.files = []
                    playlistDialog.show()
                }
                onPlaylistsRequested: {
                    libraryView.section = "playlists"
                    appWindow.view = "library"
                }
                onNetworkStreamRequested: networkDialog.show()
                onMenuRequested: appMenu.openAt(Qt.point(47, 40))
            }

            LibraryView {
                id: libraryView

                anchors.fill: parent
                visible: appWindow.view === "library"
                onPlayerRequested: appWindow.view = "player"
                onPlayRequested: paths => appWindow.play(paths)
                onMenuRequested: appMenu.openAt(Qt.point(47, 40))
                onNetworkStreamRequested: networkDialog.show()
                onTracksRequested: (kind, target, path) => appWindow.editTracks(kind, target, path)
                onInfoRequested: (heading, sections) => infoDialog.showSheet(heading, sections)
                onPropertiesRequested: path => {
                    LibraryBridge.requestProperties(path)
                    propertiesDialog.show()
                }
                confirm: appWindow.confirm
                onRenamePlaylistRequested: playlist => nameDialog.ask(qsTr("Rename Playlist"), qsTr("Playlist Name"), playlist.title,
                    name => LibraryBridge.renamePlaylist(playlist.id, name))
                onNewPlaylistRequested: files => {
                    playlistDialog.files = files
                    playlistDialog.show()
                }
            }

            Connections {
                target: appWindow
                function onPlayRequested(urls) { playerView.play(urls) }
                function onRecentRequested() {
                    libraryView.section = "recent"
                    appWindow.view = "library"
                }
            }
        }
    }

    ResizeBorder { enabled: !appWindow.scene }

    Window {
        id: networkDialog
        onActiveFocusItemChanged: Reveal.reveal(activeFocusItem)

        width: 1048
        height: 631
        flags: Qt.Dialog | Qt.FramelessWindowHint
        modality: Qt.ApplicationModal
        transientParent: appWindow
        color: "transparent"
        title: qsTr("Open Network Stream")
        onVisibleChanged: if (visible) requestActivate()

        Loader {
            anchors.fill: parent
            active: networkDialog.visible
            focus: true
            onLoaded: (item as OpenNetworkStream).focusUrl()
            sourceComponent: OpenNetworkStream {
                focus: true
                onMoveRequested: networkDialog.startSystemMove()
                onCloseRequested: networkDialog.close()
                onAccepted: (urls, playlistName) => {
                    if (playlistName !== "")
                        LibraryBridge.createPlaylist(playlistName, JSON.stringify(urls), "")
                    appWindow.play(urls)
                    networkDialog.close()
                }
                Keys.onEscapePressed: networkDialog.close()
            }
        }
    }

    Shortcut { sequence: "Ctrl+D"; onActivated: discDialog.show() }
    // Ctrl+C copies in a text field first; elsewhere it opens a capture, as in VLC 3.
    Shortcut { sequence: "Ctrl+C"; onActivated: captureDialog.show() }

    Window {
        id: captureDialog
        onActiveFocusItemChanged: Reveal.reveal(activeFocusItem)

        width: 1048
        height: 440
        flags: Qt.Dialog | Qt.FramelessWindowHint
        modality: Qt.ApplicationModal
        transientParent: appWindow
        color: "transparent"
        title: qsTr("Open Capture Device")
        onVisibleChanged: if (visible) requestActivate()

        Loader {
            anchors.fill: parent
            active: captureDialog.visible
            focus: true
            sourceComponent: OpenCaptureDevice {
                focus: true
                onMoveRequested: captureDialog.startSystemMove()
                onCloseRequested: captureDialog.close()
                onAccepted: entry => {
                    appWindow.play([entry])
                    captureDialog.close()
                }
                Keys.onEscapePressed: captureDialog.close()
            }
        }
    }

    Window {
        id: discDialog
        onActiveFocusItemChanged: Reveal.reveal(activeFocusItem)

        width: 1048
        height: 440
        flags: Qt.Dialog | Qt.FramelessWindowHint
        modality: Qt.ApplicationModal
        transientParent: appWindow
        color: "transparent"
        title: qsTr("Open Disc")
        onVisibleChanged: if (visible) requestActivate()

        Loader {
            anchors.fill: parent
            active: discDialog.visible
            focus: true
            sourceComponent: OpenDisc {
                focus: true
                preferred: SettingsBridge.revision >= 0 && SettingsBridge.value("playback/files-discs/default-optical-drive") !== ""
                    ? JSON.parse(SettingsBridge.value("playback/files-discs/default-optical-drive")) : "-"
                onMoveRequested: discDialog.startSystemMove()
                onCloseRequested: discDialog.close()
                onAccepted: url => {
                    appWindow.play([url])
                    discDialog.close()
                }
                Keys.onEscapePressed: discDialog.close()
            }
        }
    }

    // First run: welcome, theme and accent, shortcuts.
    Window {
        id: onboardingDialog
        onActiveFocusItemChanged: Reveal.reveal(activeFocusItem)

        width: 1090
        height: 759
        flags: Qt.Dialog | Qt.FramelessWindowHint
        modality: Qt.ApplicationModal
        transientParent: appWindow
        color: "transparent"
        title: qsTr("Welcome to VLC")
        visible: !appWindow.scene && !SettingsBridge.onboardingDone()

        Loader {
            anchors.fill: parent
            active: onboardingDialog.visible
            sourceComponent: Onboarding {
                id: firstRun

                folder: SettingsBridge.defaultMediaFolder()
                theme: appWindow.themeChoice
                onBrowseRequested: firstRunFolder.open()
                onThemeChosen: choice => SettingsBridge.setValue("general/appearance/theme", JSON.stringify(choice))
                onAccentChosen: accent => SettingsBridge.setValue("general/appearance/accent-color", JSON.stringify(accent))
                onFinished: {
                    if (folder !== "")
                        LibraryBridge.addFolder(folder)
                    SettingsBridge.finishOnboarding()
                    onboardingDialog.close()
                }

                PlayerScreen {
                    topBar.compact: true
                    topBar.menuVisible: false
                    controls.position: 130
                    controls.duration: 1540
                    controls.volume: 50
                }

                FolderDialog {
                    id: firstRunFolder

                    title: qsTr("Choose a media folder")
                    onAccepted: firstRun.chooseFolder(selectedFolder)
                }
            }
        }
    }

    Window {
        id: subtitlesDialog
        onActiveFocusItemChanged: Reveal.reveal(activeFocusItem)

        // "subtitle" or "audio"
        property string kind: "subtitle"
        // "folder": `path` is a library folder; "file": a media file; "playlist": `path` is the playlist id.
        property string target: "folder"
        property string path
        // Kept while the target pill switches, so the other choices stay available.
        property string filePath
        property string folderPath
        property string playlistId
        // Folder the files are taken from.
        property string source

        width: 1048
        height: 800
        flags: Qt.Dialog | Qt.FramelessWindowHint
        modality: Qt.ApplicationModal
        transientParent: appWindow
        color: "transparent"
        title: kind === "audio" ? qsTr("Add Audio Tracks") : qsTr("Add Subtitles")
        onVisibleChanged: if (visible) requestActivate()

        Loader {
            id: subtitlesLoader
            anchors.fill: parent
            active: subtitlesDialog.visible
            focus: true
            sourceComponent: SubtitlesForm {
                id: subtitlesForm

                readonly property var found: {
                    // Re-evaluate when the library changes (a dependency, not a value).
                    LibraryBridge.revision // qmllint disable confusing-expression-statement
                    return JSON.parse(LibraryBridge.trackCandidates(subtitlesDialog.path, subtitlesDialog.source, subtitlesDialog.kind))
                }

                focus: true
                kind: subtitlesDialog.kind
                target: subtitlesDialog.target
                location: subtitlesDialog.source.split("/").filter(part => part !== "").slice(-4).join(" / ")
                pairs: {
                    // Re-evaluate when the library changes (a dependency, not a value).
                    LibraryBridge.revision // qmllint disable confusing-expression-statement
                    return target === "file" ? [] : JSON.parse(LibraryBridge.trackPairs(subtitlesDialog.path, subtitlesDialog.source, kind, target))
                }
                candidates: target === "file" ? found.map(file => Object.assign({}, file, { attached: ticks[file.path] ?? file.attached })) : []
                onToggled: index => ticks = Object.assign({}, ticks, { [candidates[index].path]: !candidates[index].attached })
                onBrowseRequested: subtitlesFolder.open()
                // The pills' lists open over the pill, the current choice on it (Figma `target` 1959:5325).
                onTargetRequested: pill => targetMenu.openAt(pill.mapToItem(null, -4, -9 - 48 * (target === "file" ? 0 : 1)))
                onOriginRequested: pill => originMenu.openAt(pill.mapToItem(null, -4, -9))
                onMoveRequested: subtitlesDialog.startSystemMove()
                onCloseRequested: subtitlesDialog.close()
                onSaved: {
                    if (target === "file")
                        LibraryBridge.setTracks(subtitlesDialog.path, JSON.stringify(candidates.filter(file => file.attached).map(file => file.path)), kind)
                    else
                        pairs.filter(pair => pair.file !== "").forEach(pair => {
                            const files = LibraryBridge.tracks(pair.path, kind)
                            if (!files.includes(pair.file))
                                files.push(pair.file)
                            LibraryBridge.setTracks(pair.path, JSON.stringify(files), kind)
                        })
                    subtitlesDialog.close()
                }
                Keys.onEscapePressed: subtitlesDialog.close()

                OptionMenu {
                    id: targetMenu

                    menuWidth: 209
                    inset: 2
                    radius: 6
                    options: [
                        { label: qsTr("To This File"), checked: subtitlesForm.target === "file", enabled: subtitlesDialog.filePath !== "" },
                        { label: qsTr("To This Folder"), checked: subtitlesForm.target === "folder", enabled: subtitlesDialog.folderPath !== "" },
                        { label: qsTr("To This Playlist"), checked: subtitlesForm.target === "playlist", enabled: subtitlesDialog.playlistId !== "" },
                    ]
                    onChosen: index => {
                        if (index === 0 && subtitlesDialog.filePath !== "") {
                            subtitlesDialog.path = subtitlesDialog.filePath
                            subtitlesDialog.target = "file"
                        } else if (index === 1 && subtitlesDialog.folderPath !== "") {
                            subtitlesDialog.path = subtitlesDialog.folderPath
                            subtitlesDialog.target = "folder"
                        } else if (index === 2 && subtitlesDialog.playlistId !== "") {
                            subtitlesDialog.path = subtitlesDialog.playlistId
                            subtitlesDialog.target = "playlist"
                        }
                    }
                }

                // Figma `origin` 1963:5465. OpenSubtitles needs an account; a link downloads into the cache.
                OptionMenu {
                    id: originMenu

                    menuWidth: 209
                    inset: 2
                    radius: 6
                    options: [
                        { label: qsTr("From Computer"), checked: true },
                        { label: qsTr("From OpenSubtitles"), enabled: false },
                        { label: qsTr("From Link ...") },
                    ].filter(option => subtitlesForm.kind === "subtitle" || option.label !== qsTr("From OpenSubtitles"))
                    onChosen: index => {
                        const link = subtitlesForm.kind === "subtitle" ? index === 2 : index === 1
                        if (link)
                            nameDialog.ask(qsTr("From Link"), subtitlesForm.kind === "audio" ? qsTr("Address of the audio file") : qsTr("Address of the subtitle file"), "https://", appWindow.attachLink, "", qsTr("Add"), true)
                    }
                }

                FolderDialog {
                    id: subtitlesFolder

                    title: subtitlesForm.kind === "audio" ? qsTr("Folder with the audio files") : qsTr("Folder with the subtitle files")
                    onAccepted: subtitlesDialog.source = decodeURIComponent(selectedFolder.toString().replace(/^file:\/\//, ""))
                }
            }
        }
    }

    Window {
        id: shortcutsDialog
        onActiveFocusItemChanged: Reveal.reveal(activeFocusItem)

        width: 1048
        height: 800
        flags: Qt.Dialog | Qt.FramelessWindowHint
        modality: Qt.ApplicationModal
        transientParent: appWindow
        color: "transparent"
        title: qsTr("Keyboard Shortcuts")
        onVisibleChanged: if (visible) requestActivate()

        Loader {
            anchors.fill: parent
            active: shortcutsDialog.visible
            focus: true
            sourceComponent: KeyboardShortcuts {
                focus: true
                // The first two sections are Figma's; the others list the rest of the app's shortcuts the same way.
                sections: [
                    [qsTr("Basic"), [["toggle_fullscreen", qsTr("Toggle fullscreen")], ["exit_fullscreen", qsTr("Exit fullscreen / close dialog")],
                        ["show_time", qsTr("Show playback position and time")], ["show_controls", qsTr("Show interface controls in fullscreen")]]],
                    [qsTr("Playback"), [["play_pause", qsTr("Play / pause")], ["stop", qsTr("Stop playback")], ["next", qsTr("Next track")],
                        ["previous", qsTr("Previous track")], ["next_program", qsTr("Next program / Service ID")],
                        ["seek_forward", qsTr("Seek forward")], ["seek_backward", qsTr("Seek backward")],
                        ["frame_forward", qsTr("Next frame")], ["frame_backward", qsTr("Previous frame")],
                        ["cycle_subtitles", qsTr("Cycle subtitle track")], ["cycle_audio", qsTr("Cycle audio track")],
                        ["snapshot", qsTr("Take a snapshot")], ["record", qsTr("Record")],
                        ["jump_very_short_forward", qsTr("Very short jump forward")], ["jump_very_short_backward", qsTr("Very short jump backward")],
                        ["jump_medium_forward", qsTr("Medium jump forward")], ["jump_medium_backward", qsTr("Medium jump backward")],
                        ["jump_long_forward", qsTr("Long jump forward")], ["jump_long_backward", qsTr("Long jump backward")],
                        ["faster", qsTr("Faster")], ["slower", qsTr("Slower")], ["normal_speed", qsTr("Normal speed")],
                        ["ab_loop", qsTr("A-B loop: mark A, mark B, off")], ["go_to_time", qsTr("Go to time")],
                        ["media_information", qsTr("Media information")]]],
                    [qsTr("Video"), [["cycle_aspect_ratio", qsTr("Cycle aspect ratio")], ["cycle_crop", qsTr("Cycle crop")],
                        ["cycle_zoom", qsTr("Cycle zoom")], ["toggle_deinterlace", qsTr("Deinterlacing on / off")]]],
                    [qsTr("Audio"), [["volume_up", qsTr("Volume up")], ["volume_down", qsTr("Volume down")], ["mute", qsTr("Mute")],
                        ["audio_delay_up", qsTr("Audio delay up")], ["audio_delay_down", qsTr("Audio delay down")]]],
                    [qsTr("Subtitles"), [["subtitle_delay_up", qsTr("Subtitle delay up")], ["subtitle_delay_down", qsTr("Subtitle delay down")]]],
                    [qsTr("Application"), [["open_file", qsTr("Open files")], ["open_folder", qsTr("Open a folder")],
                        ["open_network", qsTr("Open a network stream")], ["open_settings", qsTr("Settings")],
                        ["toggle_queue", qsTr("Show / hide queue")], ["toggle_library", qsTr("Show / hide file browser")]]],
                ].map(([title, actions]) => ({ title: title, actions: actions.map(([id, label]) => ({ id: id, label: label, keys: Hotkeys.of(id) })) }))
                onMoveRequested: shortcutsDialog.startSystemMove()
                onCloseRequested: shortcutsDialog.close()
                onSaved: edits => {
                    for (const action in edits)
                        SettingsBridge.setShortcut(action, edits[action])
                    shortcutsDialog.close()
                }
            }
        }
    }

    Window {
        id: settingsDialog
        onActiveFocusItemChanged: Reveal.reveal(activeFocusItem)

        width: 1048
        height: 865
        flags: Qt.Dialog | Qt.FramelessWindowHint
        transientParent: appWindow
        color: "transparent"
        title: qsTr("Settings")
        onVisibleChanged: if (visible) requestActivate()

        Loader {
            anchors.fill: parent
            active: settingsDialog.visible
            focus: true
            sourceComponent: SettingsWindow {
                focus: true
                live: true
                confirm: appWindow.confirm
                onMoveRequested: settingsDialog.startSystemMove()
                onShortcutsRequested: shortcutsDialog.show()
                onCloseRequested: settingsDialog.close()
                Keys.onEscapePressed: settingsDialog.close()
            }
        }
    }

    // The desktop's own tray icon and menu (D-037, D-050).
    Platform.SystemTrayIcon {
        id: tray

        // No tray on this desktop (no StatusNotifier host and no X11 tray): no icon.
        visible: appWindow.trayOn && available
        icon.name: "vlc"
        tooltip: appWindow.title
        onActivated: reason => {
            if (reason === Platform.SystemTrayIcon.Trigger)
                appWindow.raiseWindow()
        }

        menu: Platform.Menu {
            Platform.MenuItem {
                text: appWindow.visible ? qsTr("Hide") : qsTr("Show")
                onTriggered: appWindow.visible ? appWindow.hide() : appWindow.raiseWindow()
            }
            Platform.MenuItem {
                text: PlayerBridge.paused || PlayerBridge.path === "" ? qsTr("Play") : qsTr("Pause")
                enabled: PlayerBridge.path !== ""
                onTriggered: PlayerBridge.togglePause()
            }
            Platform.MenuItem {
                text: qsTr("Previous")
                enabled: PlayerBridge.path !== ""
                onTriggered: PlayerBridge.previous()
            }
            Platform.MenuItem {
                text: qsTr("Next")
                enabled: PlayerBridge.path !== ""
                onTriggered: PlayerBridge.next()
            }
            Platform.MenuSeparator {}
            Platform.MenuItem {
                text: qsTr("Quit")
                onTriggered: Qt.quit()
            }
        }
    }

    Window {
        id: confirmDialog

        property string message
        property string confirmLabel
        // The action waiting for the answer (none for an error).
        property list<var> pending: []

        function question(title, message, label, run) {
            confirmDialog.title = title
            confirmDialog.message = message
            confirmDialog.confirmLabel = label
            confirmDialog.pending = run ? [run] : []
            show()
        }

        width: 581
        height: 222
        flags: Qt.Dialog | Qt.FramelessWindowHint
        modality: Qt.ApplicationModal
        transientParent: appWindow
        color: "transparent"
        onVisibleChanged: if (visible) requestActivate()

        Loader {
            anchors.fill: parent
            active: confirmDialog.visible
            focus: true
            sourceComponent: ConfirmDialog {
                focus: true
                title: confirmDialog.title
                message: confirmDialog.message
                confirmLabel: confirmDialog.confirmLabel
                onMoveRequested: confirmDialog.startSystemMove()
                onCloseRequested: confirmDialog.close()
                onAccepted: {
                    const run = confirmDialog.pending[0]
                    confirmDialog.close()
                    if (run)
                        run()
                }
                Keys.onEscapePressed: confirmDialog.close()
            }
        }
    }

    // "Properties & Metadata" of a file (D-029).
    Window {
        id: propertiesDialog

        width: 640
        height: 560
        flags: Qt.Dialog | Qt.FramelessWindowHint
        modality: Qt.ApplicationModal
        transientParent: appWindow
        color: "transparent"
        title: qsTr("Properties & Metadata")
        onVisibleChanged: if (visible) requestActivate()

        Loader {
            anchors.fill: parent
            active: propertiesDialog.visible
            focus: true
            sourceComponent: MediaProperties {
                focus: true
                title: propertiesDialog.title
                info: LibraryBridge.properties ? JSON.parse(LibraryBridge.properties) : ({})
                onMoveRequested: propertiesDialog.startSystemMove()
                onCloseRequested: propertiesDialog.close()
                Keys.onEscapePressed: propertiesDialog.close()
            }
        }
    }

    // Read-only sheets: About, and the info of a folder or a playlist.
    Window {
        id: infoDialog

        property var sections: []

        function showSheet(heading, sections) {
            title = heading
            infoDialog.sections = sections
            show()
        }

        width: 640
        height: 560
        flags: Qt.Dialog | Qt.FramelessWindowHint
        modality: Qt.ApplicationModal
        transientParent: appWindow
        color: "transparent"
        onVisibleChanged: if (visible) requestActivate()

        Loader {
            anchors.fill: parent
            active: infoDialog.visible
            focus: true
            sourceComponent: InfoDialog {
                focus: true
                title: infoDialog.title
                sections: infoDialog.sections
                onMoveRequested: infoDialog.startSystemMove()
                onCloseRequested: infoDialog.close()
                Keys.onEscapePressed: infoDialog.close()
            }
        }
    }

    function showAbout() {
        const versions = JSON.parse(PlayerBridge.versions())
        infoDialog.showSheet(qsTr("About VLC"), [
            { title: qsTr("VLC Media Player"), rows: [
                [qsTr("Version"), AppContext.version()],
                [qsTr("Design"), qsTr("VLC Redesign (Community), Figma")],
            ] },
            { title: qsTr("Built with"), rows: [
                [qsTr("Playback"), versions.mpv],
                [qsTr("Decoding"), versions.ffmpeg ? "FFmpeg " + versions.ffmpeg : ""],
                [qsTr("Interface"), "Qt " + AppContext.qtVersion()],
            ] },
            { title: qsTr("Files"), rows: [
                [qsTr("Settings"), SettingsBridge.configFolder().replace("file://", "")],
            ] },
        ])
    }

    // Asks for a name, then calls `done` with it.
    Window {
        id: nameDialog
        onActiveFocusItemChanged: Reveal.reveal(activeFocusItem)

        property string heading
        property string name
        property var done: name => {}

        property string note
        property string confirmLabel: qsTr("Save")
        property bool keepOpen: false
        property bool busy: false

        function ask(title, heading, name, done, note, confirm, keepOpen = false) {
            nameDialog.title = title
            nameDialog.heading = heading
            nameDialog.name = name
            nameDialog.done = done
            nameDialog.note = note ?? ""
            nameDialog.confirmLabel = confirm ?? qsTr("Save")
            nameDialog.keepOpen = keepOpen
            nameDialog.busy = false
            nameDialog.height = nameDialog.note === "" ? 262 : 318
            show()
        }

        width: 581
        height: 262
        flags: Qt.Dialog | Qt.FramelessWindowHint
        modality: Qt.ApplicationModal
        transientParent: appWindow
        color: "transparent"
        onVisibleChanged: {
            if (visible)
                requestActivate()
            else {
                if (appWindow.linkRequest !== "")
                    LibraryBridge.cancelLink(appWindow.linkRequest)
                appWindow.linkRequest = ""
                busy = false
            }
        }

        Loader {
            anchors.fill: parent
            active: nameDialog.visible
            focus: true
            onLoaded: item.focusName()
            sourceComponent: NameDialog {
                focus: true
                title: nameDialog.title
                heading: nameDialog.heading
                name: nameDialog.name
                note: nameDialog.note
                confirmLabel: nameDialog.confirmLabel
                busy: nameDialog.busy
                onMoveRequested: nameDialog.startSystemMove()
                onCloseRequested: nameDialog.close()
                onAccepted: name => {
                    if (!nameDialog.keepOpen)
                        nameDialog.close()
                    nameDialog.done(name)
                }
                Keys.onEscapePressed: nameDialog.close()
            }
        }
    }

    Window {
        id: playlistDialog
        onActiveFocusItemChanged: Reveal.reveal(activeFocusItem)

        // Files the dialog starts with.
        property list<string> files

        width: 713
        height: 589
        flags: Qt.Dialog | Qt.FramelessWindowHint
        modality: Qt.ApplicationModal
        transientParent: appWindow
        color: "transparent"
        title: qsTr("New Playlist")
        onVisibleChanged: if (visible) requestActivate()

        Loader {
            anchors.fill: parent
            active: playlistDialog.visible
            focus: true
            onLoaded: item.focusName()
            sourceComponent: NewPlaylist {
                id: playlistForm

                focus: true
                files: playlistDialog.files
                onMoveRequested: playlistDialog.startSystemMove()
                onCloseRequested: playlistDialog.close()
                onFilesRequested: playlistFiles.open()
                onAccepted: (name, files) => {
                    LibraryBridge.createPlaylist(name, JSON.stringify(files), playlistForm.thumbnail)
                    playlistDialog.close()
                }
                Keys.onEscapePressed: playlistDialog.close()

                FileDialog {
                    id: playlistFiles

                    title: qsTr("Add files to the playlist")
                    fileMode: FileDialog.OpenFiles
                    onAccepted: playlistForm.add(selectedFiles)
                }
            }
        }
    }

    // Single-component scenes for visual diffs (`vlc2 --scene X --screenshot out.png`).
    Rectangle {
        id: sceneFrame
        visible: !!appWindow.scene
        width: sceneLoader.implicitWidth
        height: sceneLoader.implicitHeight
        color: AppContext.sceneBackground()
        Loader {
            id: sceneLoader
            active: !!appWindow.scene
            source: appWindow.scene ? Qt.resolvedUrl("scenes/" + appWindow.scene + ".qml") : ""
        }
    }

    Timer {
        // Two frames are not always enough for text layout; wait a moment.
        interval: 400
        running: !!appWindow.screenshotPath && sceneLoader.status === Loader.Ready
        onTriggered: sceneFrame.grabToImage(result => {
            if (!result.saveToFile(appWindow.screenshotPath))
                console.error("cannot write", appWindow.screenshotPath)
            Qt.exit(0)
        }, Qt.size(sceneFrame.width, sceneFrame.height))
    }
}
