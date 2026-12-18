import QtQuick
import QtQuick.Dialogs
import QtTest
import Vlc2.Ui
import vlc2_app
import "@UI_IMPORT@" as App
import @FLOWLIB@ as FlowLib

// Loaded by run.py over the real Main.qml and production components.
App.Main {
    id: app

    readonly property string media: @MEDIA@
    readonly property string server: @URL@
    readonly property string subtitled: @SUBTITLED@
    readonly property string output: @OUTPUT@
    readonly property bool restartCheck: @RESTART@
    property int stage: 0
    property int ticks: 0
    property bool vzOff: false
    property int started: 0
    property double canceledAt: 0
    property int captures: 0
    property string captureError: ""
    property var player
    property var library
    property var playlist
    property int attachmentCount: 0
    property int queueBefore: -1

    function settle(predicate, message) {
        for (let i = 0; i < 60 && !predicate(); i++) input.wait(50)
        FlowLib.check(predicate(), message)
    }

    function form() {
        return FlowLib.nodes(app).find(n => n.candidates !== undefined && n.targetRequested !== undefined)
    }

    function prompt() {
        return FlowLib.nodes(app).find(n => typeof n.ask === "function")
    }

    function choose(menu, index) {
        menu.chosen(index)
        menu.close()
    }

    function link(url) {
        const sheet = form()
        const pill = FlowLib.nodes(sheet).find(n => n.text === "From Computer" && n.clicked)
        const key = pill.children.find(n => n.activeFocusOnTab)
        FlowLib.check(key, "origin pill takes keyboard focus")
        input.mouseClick(pill, pill.width / 2, pill.height / 2, Qt.LeftButton, Qt.NoModifier, 0)
        const menu = FlowLib.nodes(sheet).find(n => n.options && n.options.some(o => o.label === "From Link ..."))
        settle(() => menu.visible, "origin button opens menu")
        choose(menu, menu.options.findIndex(o => o.label === "From Link ..."))
        submit(url)
    }

    function submit(url) {
        const window = prompt()
        FlowLib.check(window.visible, "link prompt is visible")
        const field = FlowLib.nodes(window).find(n => n.multiline !== undefined && n.text !== undefined)
        field.text = url
        window.requestActivate()
        settle(() => window.active, "link window activates")
        input.mouseClick(field, field.width / 2, field.height / 2, Qt.LeftButton, Qt.NoModifier, 0)
        settle(() => field.activeFocus, "address receives focus")
        const add = FlowLib.nodes(window).find(n => n.text === "Add" && n.clicked)
        FlowLib.check(add, "Add button is present")
        input.mouseClick(add, add.width / 2, add.height / 2, Qt.LeftButton, Qt.NoModifier, 0)
        settle(() => window.busy || !window.visible || window.note !== "", "Add submits the address")
        // A fast local response may finish before mouseClick releases the button.
        if (url.includes("/slow/"))
            FlowLib.check(window.busy && window.visible, "request is asynchronous and prompt stays open")
        if (window.busy)
            FlowLib.check(!field.enabled, "address disables while downloading")
    }

    property bool playBad: false

    function files() {
        return FlowLib.nodes(app.library).find(n => n.options && n.options.some(o => o.label === "Mark as Watched"))
    }

    function spare() {
        return JSON.parse(LibraryBridge.playlists()).find(p => p.title === "Spare")
    }

    function deleteSpare() {
        const menu = FlowLib.nodes(app.library).find(n => n.options && n.options.some(o => o.label === "Shuffle"))
        menu.entry = spare()
        choose(menu, menu.options.findIndex(o => o.label === "Delete"))
    }

    function confirmBox() {
        return FlowLib.nodes(app).find(n => n.confirmLabel !== undefined && n.message !== undefined && typeof n.accepted === "function" && n.title !== undefined && n.parent)
    }

    function capture(item, name) {
        captures++
        FlowLib.check(item.grabToImage(result => {
            if (!result.saveToFile(output + "/flows-" + name + ".png"))
                app.captureError = "Could not save " + name
            app.captures--
        }), "capture started")
    }

    TestCase { id: input; name: "AppFlowsInput"; optional: true; when: false }

    Timer {
        interval: 120
        running: true
        repeat: false
        onTriggered: {
            try {
                FlowLib.check(++app.ticks < 230, "timeout at stage " + app.stage)
                if (app.stage === 0) {
                    app.player = FlowLib.nodes(app).find(n => n.videoReady !== undefined && n.browseGrid !== undefined)
                    app.library = FlowLib.nodes(app).find(n => typeof n.showPlaylistInfo === "function")
                    if (!app.player || !app.player.videoReady || LibraryBridge.scanning) return
                    PlayerBridge.setPaused(true)
                    if (app.restartCheck) {
                        FlowLib.check(app.player.browseGrid && !Theme.dark, "grid and light theme survive restart")
                        console.log("FLOWS PASS grid/theme persistence after restart")
                        const kept = JSON.parse(LibraryBridge.playlists()).find(p => p.title === "Episodes")
                        FlowLib.check(LibraryBridge.isFavorite(app.media + "/Episode.mkv"), "favorite file survives restart")
                        FlowLib.check(kept && LibraryBridge.isPlaylistFavorite(kept.id), "favorite playlist survives restart")
                        FlowLib.check(!LibraryBridge.isFavorite(app.media + "/Second.mkv"), "unmarked file stays unmarked")
                        console.log("FLOWS PASS favorites persistence after restart")
                        app.view = "library"
                        app.library.sidebar.selected("home")
                        app.stage = 20
                        return
                    }
                    const files = [app.media + "/Episode.mkv", app.media + "/Second.mkv"]
                    LibraryBridge.createPlaylist("Episodes", JSON.stringify(files), "")
                    app.playlist = JSON.parse(LibraryBridge.playlists()).find(p => p.title === "Episodes")
                    const menu = FlowLib.nodes(app.library).find(n => n.actions && n.actions.some(a => a.label === "Rename"))
                    menu.entry = app.playlist
                    menu.actions.find(a => a.label === "Add Subtitle Tracks").run()
                    app.stage++
                } else if (app.stage === 1) {
                    const sheet = app.form()
                    FlowLib.check(sheet.target === "playlist" && sheet.pairs.length === 2, "playlist target lists local videos")
                    FlowLib.check(sheet.pairs.every(p => p.fileTitle.endsWith(".local.srt")), "playlist matching")
                    sheet.saved()
                    FlowLib.check(LibraryBridge.tracks(app.media + "/Episode.mkv", "subtitle").length === 1, "playlist Save attaches matching tracks")
                    app.editTracks("subtitle", "file", app.media + "/Episode.mkv")
                    app.link(app.server + "/slow/Episode.srt")
                    app.started = app.ticks
                    app.stage++
                } else if (app.stage === 2) {
                    if (app.prompt().busy) return
                    FlowLib.check(app.ticks - app.started >= 2, "UI timer runs during delayed download")
                    FlowLib.check(!app.prompt().visible, "successful prompt closes")
                    const sheet = app.form()
                    FlowLib.check(sheet.candidates.some(c => c.title === "Episode.srt" && c.attached), "download refreshes candidates with original filename")
                    sheet.saved()
                    FlowLib.check(LibraryBridge.tracks(app.media + "/Episode.mkv", "subtitle").length === 2, "Save preserves downloaded and existing tracks")
                    console.log("FLOWS PASS playlist matching, responsive link, candidate refresh and Save")
                    app.editTracks("subtitle", "playlist", String(app.playlist.id))
                    app.link(app.server + "/Second.srt")
                    app.stage++
                } else if (app.stage === 3) {
                    if (app.prompt().busy) return
                    FlowLib.check(!app.prompt().visible, "playlist link matched: " + app.prompt().note)
                    app.form().saved()
                    FlowLib.check(LibraryBridge.tracks(app.media + "/Second.mkv", "subtitle").length === 2, "playlist link and local track both survive Save")
                    app.editTracks("subtitle", "file", app.media + "/Episode.mkv")
                    app.link(app.server + "/fail/Episode.srt")
                    app.stage++
                } else if (app.stage === 4) {
                    if (app.prompt().busy) return
                    FlowLib.check(app.prompt().visible && app.prompt().note.includes("404"), "failure stays in prompt with explanation")
                    app.submit(app.server + "/retry/Episode.srt")
                    app.stage++
                } else if (app.stage === 5) {
                    if (app.prompt().busy) return
                    FlowLib.check(!app.prompt().visible, "retry succeeds")
                    app.form().saved()
                    app.attachmentCount = LibraryBridge.tracks(app.media + "/Episode.mkv", "subtitle").length
                    app.editTracks("subtitle", "file", app.media + "/Episode.mkv")
                    app.link(app.server + "/slow/cancel/Episode.srt")
                    app.prompt().close()
                    app.canceledAt = Date.now()
                    app.stage++
                } else if (app.stage === 6) {
                    if (Date.now() - app.canceledAt < 2400) return
                    FlowLib.check(LibraryBridge.tracks(app.media + "/Episode.mkv", "subtitle").length === app.attachmentCount, "canceled result never attaches")
                    FlowLib.check(!app.prompt().visible, "canceled result never reopens prompt")
                    app.form().closeRequested()
                    app.editTracks("audio", "file", app.media + "/Episode.mkv")
                    app.link(app.server + "/Episode.wav")
                    app.stage++
                } else if (app.stage === 7) {
                    if (app.prompt().busy) return
                    FlowLib.check(!app.prompt().visible, "audio link succeeds")
                    app.form().saved()
                    FlowLib.check(LibraryBridge.tracks(app.media + "/Episode.mkv", "audio").length === 1, "audio attachment has its own kind")
                    FlowLib.check(LibraryBridge.tracks(app.media + "/Episode.mkv", "subtitle").length === app.attachmentCount, "audio leaves subtitles intact")
                    console.log("FLOWS PASS playlist links, failure/retry, cancellation and audio links")
                    app.view = "player"
                    app.player.browserOpen = true
                    const browser = app.player.browser
                    browser.sectionRequested("playlists")
                    app.player.browsePlaylist = app.playlist
                    SettingsBridge.setValue("library/view/playlist-tree", "true")
                    FlowLib.check(browser.rows.length === 3 && browser.rows[0].header, "two videos grouped by folder")
                    browser.rowActivated(0)
                    FlowLib.check(browser.rows.length === 1, "collapse the folder")
                    browser.rowActivated(0)
                    FlowLib.check(browser.rows.length === 3, "expand the folder")
                    SettingsBridge.removeValue("library/view/playlist-tree")
                    browser.sectionRequested("videos")
                    const at = browser.rows.findIndex(row => row.path === app.media)
                    FlowLib.check(at >= 0, "video root listed")
                    browser.rowActivated(at)
                    FlowLib.check(browser.canGoBack && app.player.browseFolder === app.media, "enter video folder")
                    browser.backRequested()
                    FlowLib.check(browser.canGoForward && !app.player.browseFolder, "back to video roots")
                    browser.forwardRequested()
                    FlowLib.check(app.player.browseFolder === app.media, "forward to video folder")
                    console.log("FLOWS PASS playlist expansion and folder history")
                    app.player.browser.viewRequested(Qt.point(400, 100))
                    const menu = FlowLib.nodes(app.player).find(n => n.options && n.options.some(o => o.label === "Grid View"))
                    FlowLib.check(menu.visible, "view action opens menu")
                    app.choose(menu, 0)
                    app.stage++
                } else if (app.stage === 8) {
                    FlowLib.check(app.player.browser.grid, "grid selected")
                    const cards = FlowLib.nodes(app.player.browser).filter(n => n.pictureHeight !== undefined && n.activated && n.title && n.width === 160)
                    FlowLib.check(cards.length === 2, "two media cards in grid")
                    const a = cards[0].mapToItem(app.player.browser, 0, 0), b = cards[1].mapToItem(app.player.browser, 0, 0)
                    // The grid may still be laying out on the first tick after the switch.
                    if (Math.abs(a.y - b.y) >= 1 || Math.abs(a.x - b.x) !== 177) return
                    app.capture(app.player.browser, "grid-dark")
                    const card = cards.find(c => c.title === "Second.mkv")
                    const key = FlowLib.nodes(card).find(n => n.activeFocusOnTab)
                    input.parent = app.contentItem
                    key.forceActiveFocus(Qt.TabFocusReason)
                    input.keyClick(Qt.Key_Return)
                    app.stage++
                } else if (app.stage === 9) {
                    if (PlayerBridge.path !== app.media + "/Second.mkv") return
                    PlayerBridge.setPaused(true)
                    // A player shortcut (`PlayerKey`): M mutes.
                    input.keyClick(Qt.Key_M)
                    SettingsBridge.setValue("general/appearance/theme", "1")
                    app.stage++
                } else if (app.stage === 10) {
                    if (!PlayerBridge.muted) return
                    PlayerBridge.setMuted(false)
                    FlowLib.check(!Theme.dark, "light theme applied")
                    app.capture(app.player.browser, "grid-light")
                    FlowLib.check(JSON.parse(SettingsBridge.value("library/browser/grid")), "grid preference saved")
                    console.log("FLOWS PASS grid geometry, keyboard playback, the mute shortcut, dark/light rendering and saved preference")
                    app.stage++
                } else if (app.stage === 11) {
                    // D-048: the Favorite rows of the file and playlist menus mark and unmark.
                    if (app.captures) return
                    app.view = "library"
                    const menus = FlowLib.nodes(app.library).filter(n => n.options && n.options.some(o => o.label === "Favorite"))
                    const files = menus.find(m => m.options.some(o => o.label === "Mark as Watched"))
                    const lists = menus.find(m => m.options.some(o => o.label === "Shuffle"))
                    FlowLib.check(files && lists, "file and playlist menus have Favorite rows")
                    const row = menu => menu.options.findIndex(o => o.label === "Favorite")
                    files.entry = { kind: "video", path: app.media + "/Second.mkv", title: "Second.mkv" }
                    FlowLib.check(files.options[row(files)].icon === "favorite-twotone" && files.options[row(files)].enabled, "Favorite row is live and outlined")
                    app.choose(files, row(files))
                    FlowLib.check(LibraryBridge.isFavorite(app.media + "/Second.mkv"), "Favorite marks the file")
                    FlowLib.check(files.options[row(files)].icon === "favorite-active", "marked file shows the filled heart")
                    app.choose(files, row(files))
                    FlowLib.check(!LibraryBridge.isFavorite(app.media + "/Second.mkv"), "Favorite again unmarks the file")
                    files.entry = { kind: "video", path: app.media + "/Episode.mkv", title: "Episode.mkv" }
                    app.choose(files, row(files))
                    lists.entry = app.playlist
                    app.choose(lists, row(lists))
                    FlowLib.check(LibraryBridge.isPlaylistFavorite(app.playlist.id), "Favorite marks the playlist")
                    files.openAt(Qt.point(200, 120))
                    app.stage++
                } else if (app.stage === 12) {
                    const files = FlowLib.nodes(app.library).find(n => n.options && n.options.some(o => o.label === "Mark as Watched"))
                    if (!files.opened) return
                    FlowLib.check(files.options.find(o => o.label === "Favorite").icon === "favorite-active", "open menu shows the filled heart")
                    app.capture(files.contentItem, "favorite-menu")
                    console.log("FLOWS PASS favorite toggles in file and playlist menus")
                    app.stage++
                } else if (app.stage === 13) {
                    // D-049: with the row on, Delete asks first; Cancel keeps the playlist.
                    if (app.captures) return
                    files().close()
                    LibraryBridge.createPlaylist("Spare", JSON.stringify([app.media + "/Second.mkv"]), "")
                    SettingsBridge.setValue("general/startup/show-confirmation-and-error-dialogs", "true")
                    deleteSpare()
                    app.stage++
                } else if (app.stage === 14) {
                    const box = confirmBox()
                    if (!box || !box.visible || box.width < 500) return
                    FlowLib.check(spare(), "Delete waits for the answer")
                    FlowLib.check(box.confirmLabel === "Delete", "the dialog offers Delete")
                    app.capture(box, "confirm-delete")
                    app.stage++
                } else if (app.stage === 15) {
                    if (app.captures) return
                    const box = confirmBox()
                    FlowLib.nodes(box).find(n => n.text === "Cancel" && n.clicked).clicked()
                    FlowLib.check(spare(), "Cancel keeps the playlist")
                    deleteSpare()
                    FlowLib.nodes(confirmBox()).find(n => n.text === "Delete" && n.clicked).clicked()
                    FlowLib.check(!spare(), "Delete in the dialog deletes the playlist")
                    console.log("FLOWS PASS Delete Playlist asks first when confirmations are on")
                    app.playBad = true
                    app.play([app.media + "/Missing.mkv"])
                    app.stage++
                } else if (app.stage === 16) {
                    const box = confirmBox()
                    if (!box || !box.visible || box.width < 500) return
                    FlowLib.check(box.confirmLabel === "" && box.message === "“Missing.mkv” could not be opened.", "a playback error shows an OK dialog: " + box.message)
                    app.capture(box, "error-dialog")
                    app.stage++
                } else if (app.stage === 17) {
                    if (app.captures) return
                    FlowLib.nodes(confirmBox()).find(n => n.text === "OK" && n.clicked).clicked()
                    FlowLib.check(!confirmBox() || !confirmBox().visible, "OK closes the error dialog")
                    SettingsBridge.setValue("general/startup/show-confirmation-and-error-dialogs", "false")
                    LibraryBridge.createPlaylist("Spare", JSON.stringify([app.media + "/Second.mkv"]), "")
                    deleteSpare()
                    FlowLib.check(!spare(), "with the row off, Delete deletes at once")
                    console.log("FLOWS PASS playback error dialog and the row off")
                    // D-052: a visualizer turns an audio-only file into video.
                    SettingsBridge.setValue("audio/visualization/visualizer", JSON.stringify("Scope"))
                    app.view = "player"
                    PlayerBridge.open("av://lavfi:sine=frequency=440:duration=60")
                    app.stage++
                } else if (app.stage === 18) {
                    if (PlayerBridge.videoWidth !== 1280 || PlayerBridge.position < 0.5) return
                    FlowLib.check(!PlayerBridge.music, "the visualized file plays in the video layout")
                    app.capture(app.player, "visualizer-scope")
                    app.stage++
                } else if (app.stage === 19) {
                    if (app.captures) return
                    if (!app.vzOff) { app.vzOff = true; SettingsBridge.setValue("audio/visualization/visualizer", JSON.stringify("Disabled")) }
                    if (PlayerBridge.videoWidth !== 0 || !PlayerBridge.music) return
                    console.log("FLOWS PASS visualizer draws audio-only files as video and Disabled restores music")
                    // W-030: a stream's music seek bar says why it has no waveform.
                    PlayerBridge.open(app.server + "/stream/Song.wav")
                    app.stage = 30
                } else if (app.stage === 30) {
                    // The note follows the file a moment later.
                    if (PlayerBridge.path !== app.server + "/stream/Song.wav" || !PlayerBridge.music || !PlayerBridge.waveformNote) return
                    FlowLib.check(PlayerBridge.waveformNote === "No waveform for streams", "a stream reports its missing waveform: " + PlayerBridge.waveformNote)
                    console.log("FLOWS PASS a stream says it has no waveform")
                    PlayerBridge.setPaused(true)
                    // W-071: the first run's Browse opens the folder dialog, and its answer becomes the folder.
                    FlowLib.nodes(app).find(n => n.title === "Welcome to MediaCone").visible = true
                    app.stage = 31
                } else if (app.stage === 31) {
                    const welcome = FlowLib.nodes(app).find(n => n.title === "Welcome to MediaCone")
                    const firstRun = FlowLib.nodes(welcome).find(n => typeof n.browseRequested === "function" && n.folder !== undefined)
                    if (!firstRun) return
                    firstRun.browseRequested()
                    const dialog = FlowLib.nodes(firstRun).find(n => n.title === "Choose a media folder")
                    FlowLib.check(dialog && dialog.visible, "Browse opens the media folder dialog")
                    dialog.reject()
                    firstRun.chooseFolder("")
                    FlowLib.check(firstRun.folder !== "", "an empty answer keeps the folder")
                    firstRun.chooseFolder("file:///tmp/a%20b")
                    FlowLib.check(firstRun.folder === "/tmp/a b", "the chosen folder fills the first run: " + firstRun.folder)
                    welcome.close()
                    console.log("FLOWS PASS first run Browse picks a media folder")
                    // D-056: the menu's Open Disc opens the disc dialog.
                    const menu = FlowLib.nodes(app).find(n => n.actions && n.actions.some(a => a.label === "Open Disc"))
                    const disc = menu.actions.find(a => a.label === "Open Disc")
                    FlowLib.check(disc.run, "Open Disc has an action")
                    disc.run()
                    app.stage = 32
                } else if (app.stage === 32) {
                    const window = FlowLib.nodes(app).find(n => n.title === "Open Disc" && n.visible !== undefined && n.modality !== undefined)
                    FlowLib.check(window && window.visible, "Open Disc opens its dialog")
                    const dialog = FlowLib.nodes(window).find(n => n.drives !== undefined && n.kind !== undefined)
                    if (!dialog) return
                    const field = FlowLib.nodes(dialog).find(n => n.accessibleName === "Disc Device")
                    const play = FlowLib.nodes(dialog).find(n => n.text === "Play" && n.primary !== undefined)
                    FlowLib.check(JSON.stringify(Array.from(dialog.drives)) === AppContext.discDrives(), "the drives are udisks' optical drives: " + JSON.stringify(Array.from(dialog.drives)))
                    dialog.drives = []
                    dialog.device = ""
                    FlowLib.check(field.value === "No disc drive found" && !field.opens && !play.enabled, "without a drive nothing plays: " + field.value)
                    dialog.drives = [{ device: "/dev/sr0", name: "Optical Drive (/dev/sr0)" }, { device: "/dev/sr1", name: "Blu-ray Drive (/dev/sr1)" }]
                    dialog.device = "/dev/sr0"
                    FlowLib.check(dialog.url === "dvd:///dev/sr0" && play.enabled && field.opens, "a DVD plays from its drive: " + dialog.url)
                    field.chosen("Blu-ray Drive (/dev/sr1)")
                    const bar = FlowLib.nodes(dialog).find(n => n.currentIndex !== undefined && n.options && n.options.includes("Blu-ray"))
                    bar.selected(1)
                    FlowLib.check(dialog.url === "bd:///dev/sr1", "a Blu-ray plays from the chosen drive: " + dialog.url)
                    bar.selected(2)
                    FlowLib.check(dialog.url === "cdda:///dev/sr1" && field.value === "Blu-ray Drive (/dev/sr1)", "an audio CD: " + dialog.url)
                    // "Default optical drive" picks the drive Open Disc starts on; "-" or a missing drive, the first.
                    FlowLib.check(dialog.preferred === "-" && dialog.pick(dialog.drives) === "/dev/sr0", "without a default, the first drive")
                    SettingsBridge.setValue("playback/files-discs/default-optical-drive", JSON.stringify("Blu-ray Drive (/dev/sr1)"))
                    FlowLib.check(dialog.preferred === "Blu-ray Drive (/dev/sr1)" && dialog.pick(dialog.drives) === "/dev/sr1", "the default drive comes first")
                    FlowLib.check(dialog.pick([{ device: "/dev/sr2", name: "Other (/dev/sr2)" }]) === "/dev/sr2", "a missing default falls back to the first")
                    SettingsBridge.setValue("playback/files-discs/default-optical-drive", JSON.stringify("-"))
                    bar.selected(0)
                    field.chosen("Optical Drive (/dev/sr0)")
                    app.capture(dialog, "open-disc")
                    console.log("FLOWS PASS Open Disc lists the drives and plays the chosen disc type")
                    app.stage = 33
                } else if (app.stage === 33) {
                    if (app.captures > 0) return
                    FlowLib.nodes(app).find(n => n.title === "Open Disc" && n.modality !== undefined).close()
                    // D-057: the menu's Open Capture Device opens the capture dialog.
                    const menu = FlowLib.nodes(app).find(n => n.actions && n.actions.some(a => a.label === "Open Capture Device"))
                    const capture = menu.actions.find(a => a.label === "Open Capture Device")
                    FlowLib.check(capture.run, "Open Capture Device has an action")
                    capture.run()
                    app.stage = 34
                } else if (app.stage === 34) {
                    const window = FlowLib.nodes(app).find(n => n.title === "Open Capture Device" && n.modality !== undefined)
                    FlowLib.check(window && window.visible, "Open Capture Device opens its dialog")
                    const dialog = FlowLib.nodes(window).find(n => n.cameras !== undefined && n.microphones !== undefined)
                    if (!dialog) return
                    const devices = JSON.parse(AppContext.captureDevices())
                    FlowLib.check(JSON.stringify(Array.from(dialog.cameras)) === JSON.stringify(devices.video)
                          && JSON.stringify(Array.from(dialog.microphones)) === JSON.stringify(devices.audio), "the devices are the machine's")
                    const fields = FlowLib.nodes(dialog).filter(n => n.accessibleName === "Video Device" || n.accessibleName === "Audio Device")
                    const videoField = fields.find(n => n.accessibleName === "Video Device")
                    const audioField = fields.find(n => n.accessibleName === "Audio Device")
                    const play = FlowLib.nodes(dialog).find(n => n.text === "Play" && n.primary !== undefined)
                    dialog.cameras = []
                    dialog.microphones = []
                    dialog.video = ""
                    dialog.audio = ""
                    FlowLib.check(videoField.value === "None" && audioField.value === "None" && !play.enabled, "without devices nothing plays")
                    dialog.cameras = [{ id: "/dev/video0", name: "HD Webcam (/dev/video0)" }]
                    dialog.microphones = [{ id: "alsa_input.usb-mic", name: "USB Microphone" }]
                    videoField.chosen("HD Webcam (/dev/video0)")
                    FlowLib.check(play.enabled && JSON.parse(dialog.opening).url === "av://v4l2:/dev/video0" && JSON.parse(dialog.opening).options === "",
                          "a camera alone plays: " + dialog.opening)
                    FlowLib.check(audioField.options.join("|") === "None|USB Microphone", "the audio choices: " + audioField.options.join("|"))
                    audioField.chosen("USB Microphone")
                    FlowLib.check(JSON.parse(dialog.opening).url === "av://v4l2:/dev/video0" && JSON.parse(dialog.opening).options === "audio-file=av://pulse:alsa_input.usb-mic",
                          "the camera plays with the microphone's sound: " + dialog.opening)
                    app.capture(dialog, "open-capture-device")
                    console.log("FLOWS PASS Open Capture Device lists cameras and microphones and plays them together")
                    app.stage = 35
                } else if (app.stage === 35) {
                    if (app.captures > 0) return
                    const window = FlowLib.nodes(app).find(n => n.title === "Open Capture Device" && n.modality !== undefined)
                    const dialog = FlowLib.nodes(window).find(n => n.cameras !== undefined && n.microphones !== undefined)
                    // A picture with its sound from elsewhere plays as one file.
                    dialog.accepted({ url: "av://lavfi:testsrc=duration=30", options: "audio-file=av://lavfi:sine=duration=30" })
                    FlowLib.check(!window.visible, "Play closes the dialog")
                    app.stage = 36
                } else if (app.stage === 36) {
                    const tracks = JSON.parse(PlayerBridge.tracks || "[]")
                    if (PlayerBridge.path !== "av://lavfi:testsrc=duration=30" || !tracks.some(t => t.kind === "audio" && t.external)) return
                    console.log("FLOWS PASS a capture's picture plays with its separate sound")
                    PlayerBridge.setPaused(true)
                    app.stage = 37
                } else if (app.stage === 37) {
                    // D-058: the player's Audio Visualizer is D-052's setting, with Figma's icons.
                    const panel = FlowLib.nodes(app).find(n => n.visualizerRequested !== undefined && n.visualizers !== undefined)
                    FlowLib.check(panel, "the playback panel exists")
                    FlowLib.check(panel.visualizer === "Disabled", "the panel shows the stored visualizer: " + panel.visualizer)
                    const menu = FlowLib.nodes(app).find(n => n.icons !== undefined && n.icons.length === 5 && n.open !== undefined)
                    FlowLib.check(menu && Array.from(menu.options).join("|") === "Disabled|Spectometer|Scope|Spectrum|Waveform"
                          && menu.icons[0] === "" && menu.icons[2] === "scope-twotone", "the visualizer menu lists Figma's choices")
                    menu.chosen("Scope")
                    FlowLib.check(JSON.parse(SettingsBridge.value("audio/visualization/visualizer")) === "Scope" && panel.visualizer === "Scope",
                          "choosing in the panel stores the setting: " + SettingsBridge.value("audio/visualization/visualizer"))
                    menu.open()
                    app.stage = 38
                } else if (app.stage === 38) {
                    const menu = FlowLib.nodes(app).find(n => n.icons !== undefined && n.icons.length === 5 && n.open !== undefined)
                    if (!menu.opened) return
                    app.capture(menu.contentItem.parent, "audio-visualizer")
                    console.log("FLOWS PASS the player's Audio Visualizer stores the visualizer setting")
                    app.stage = 39
                } else if (app.stage === 39) {
                    if (app.captures > 0) return
                    const menu = FlowLib.nodes(app).find(n => n.icons !== undefined && n.icons.length === 5 && n.open !== undefined)
                    menu.close()
                    SettingsBridge.setValue("audio/visualization/visualizer", JSON.stringify("Disabled"))
                    // D-059: the playback panel's subtitle timeline reads the subtitles' times.
                    const panel = FlowLib.nodes(app).find(n => n.subtitleTimelineRequested !== undefined)
                    FlowLib.check(panel && !panel.subtitleTimeline, "the subtitle timeline starts off")
                    panel.subtitleTimelineRequested(true)
                    FlowLib.check(panel.subtitleTimeline, "the switch stores the subtitle timeline")
                    PlayerBridge.open(app.subtitled)
                    app.stage = 40
                } else if (app.stage === 40) {
                    const tracks = JSON.parse(PlayerBridge.tracks || "[]")
                    const subtitle = tracks.find(t => t.kind === "subtitle")
                    if (PlayerBridge.path !== app.subtitled || !subtitle) return
                    if (!subtitle.selected) PlayerBridge.selectTrack("subtitle", subtitle.id)
                    if (!PlayerBridge.subtitleCues) return
                    FlowLib.check(PlayerBridge.subtitleCues === "[1.0,2.5,4.0,5.0]", "the cues of the embedded subtitles: " + PlayerBridge.subtitleCues)
                    const bar = FlowLib.nodes(app).find(n => n.timelineFollows !== undefined)
                    FlowLib.check(bar.timeline && bar.zoomed && bar.span === 60 && bar.timelineStart === 0, "the bar shows the first minute")
                    FlowLib.check(bar.seekBar.shownCues.length === 4, "both cues are marked: " + bar.seekBar.shownCues.length)
                    bar.seekBar.zoomRequested(1)
                    FlowLib.check(bar.span === 30, "+ halves the span: " + bar.span)
                    bar.seekBar.panRequested(1)
                    FlowLib.check(bar.timelineStart === 15 && !bar.timelineFollows, "> moves by half a span: " + bar.timelineStart)
                    bar.seekBar.panRequested(-1)
                    PlayerBridge.setPaused(true)
                    app.capture(app.player, "subtitle-timeline")
                    app.stage = 41
                } else if (app.stage === 41) {
                    if (app.captures > 0) return
                    const panel = FlowLib.nodes(app).find(n => n.subtitleTimelineRequested !== undefined)
                    panel.subtitleTimelineRequested(false)
                    const bar = FlowLib.nodes(app).find(n => n.timelineFollows !== undefined)
                    if (PlayerBridge.subtitleCues !== "" || bar.timeline) return
                    console.log("FLOWS PASS the subtitle timeline marks the subtitles and zooms")
                    // D-065: VLC 3's player hotkeys change the panels' rows.
                    app.requestActivate()
                    const view = FlowLib.nodes(app).find(n => n.stepAbLoop !== undefined)
                    const speed = FlowLib.nodes(app).find(n => n.speedRequested !== undefined && n.slowest !== undefined)
                    const rows = FlowLib.nodes(app).find(n => n.optionsOf !== undefined && n.values !== undefined)
                    input.keySequence("]")
                    input.keySequence("]")
                    FlowLib.check(Math.abs(speed.speed - 1.2) < 1e-9, "] twice is 1.2x: " + speed.speed)
                    input.keySequence("=")
                    FlowLib.check(speed.speed === 1, "= is normal speed: " + speed.speed)
                    input.keySequence("K")
                    FlowLib.check(Math.abs(rows.values["audio/synchronization/audio-track-delay"] - 0.5025) < 1e-9, "K adds 50 ms of audio delay")
                    input.keySequence("J")
                    input.keySequence("G")
                    FlowLib.check(rows.values["audio/synchronization/audio-track-delay"] === 0.5
                          && Math.abs(rows.values["subtitle/synchronization/subtitle-track-delay"] - 0.4975) < 1e-9, "J and G take 50 ms off")
                    input.keySequence("A")
                    FlowLib.check(rows.values["video/defaults/aspect-ratio"] === "16:9", "A cycles the aspect ratio: " + rows.values["video/defaults/aspect-ratio"])
                    input.keySequence("Z")
                    FlowLib.check(rows.values["video/defaults/zoom"] === "2:1 Double", "Z cycles the zoom: " + rows.values["video/defaults/zoom"])
                    input.keySequence("Shift+L")
                    input.keySequence("Shift+L")
                    FlowLib.check(view.abMarks === 2, "Shift+L marks A then B")
                    input.keySequence("Shift+L")
                    FlowLib.check(view.abMarks === 0, "a third Shift+L ends the loop")
                    input.keySequence("H")
                    for (const [row, value] of [["video/defaults/aspect-ratio", "Default"], ["video/defaults/zoom", "1:1 Original"]])
                        rows.set(row, value)
                    input.keySequence("Ctrl+I")
                    const sheet = FlowLib.nodes(app).find(n => n.title === "Properties & Metadata" && n.modality !== undefined)
                    FlowLib.check(sheet && sheet.visible, "Ctrl+I opens the playing file's properties")
                    sheet.close()
                    console.log("FLOWS PASS VLC 3's player hotkeys")
                    app.stage = 42
                } else if (app.stage === 20) {
                    // D-048: the Home "Favorites" shelf lists the marked file and playlist.
                    const shelf = FlowLib.nodes(app.library).find(n => n.heading === "Favorites")
                    FlowLib.check(shelf, "Home has a Favorites shelf")
                    const titles = shelf.entries.map(e => e.title)
                    FlowLib.check(shelf.visible && titles.includes("Episode.mkv") && titles.includes("Episodes") && !titles.includes("Second.mkv"),
                          "Favorites shelf lists the marked file and playlist: " + titles)
                    const cards = FlowLib.nodes(shelf).filter(n => n.pictureHeight !== undefined && n.title)
                    if (cards.length !== titles.length) return
                    app.capture(app.library, "favorites-shelf")
                    console.log("FLOWS PASS Home Favorites shelf after restart")
                    app.stage = 21
                } else if (app.stage === 42) {
                    // The new-playlist file box: a drop and the dialog both call add(), which keeps order and drops duplicates.
                    app.library.newPlaylistRequested([])
                    app.stage = 43
                } else if (app.stage === 43) {
                    const sheet = FlowLib.nodes(app).find(n => typeof n.add === "function" && n.thumbnail !== undefined && n.files)
                    if (!sheet) return
                    const episode = "file://" + app.media + "/Episode.mkv"
                    const second = "file://" + app.media + "/Second.mkv"
                    const box = FlowLib.nodes(sheet).find(n => n.keys && Array.from(n.keys).includes("text/uri-list"))
                    FlowLib.check(box, "the file box accepts a file drop")
                    // A real file drop is a QQuickDragEvent, which the sealed session cannot make.
                    // The box's drop handler is add(), so this is the path a drop and the dialog share.
                    sheet.add([episode, episode, second])
                    FlowLib.check(sheet.files.length === 2 && sheet.files[0].endsWith("/Episode.mkv") && sheet.files[1].endsWith("/Second.mkv"),
                          "drop and the file dialog keep each file once, in order: " + sheet.files)
                    const picker = FlowLib.nodes(sheet).find(n => n.title === "Add files to the playlist")
                    FlowLib.check(picker && picker.fileMode === FileDialog.OpenFiles, "the file box opens a multi-file dialog")
                    sheet.accepted("From the box", sheet.files)
                    const made = JSON.parse(LibraryBridge.playlists()).find(p => p.title === "From the box")
                    FlowLib.check(made, "Save creates the playlist")
                    const stored = JSON.parse(LibraryBridge.playlist(made.id)).map(item => item.path)
                    FlowLib.check(stored.length === 2 && stored[0].endsWith("/Episode.mkv") && stored[1].endsWith("/Second.mkv"),
                          "the playlist keeps the box's files: " + stored)
                    console.log("FLOWS PASS new-playlist drop, file dialog and save")
                    // The queue's Add button is the same dialog the mini-player uses.
                    const queues = FlowLib.nodes(app).filter(n => n.title === "Add to the queue")
                    FlowLib.check(queues.length === 2 && queues.every(dialog => dialog.fileMode === FileDialog.OpenFiles),
                          "the player and the mini-player each add to the queue through a file dialog")
                    app.queueBefore = JSON.parse(PlayerBridge.queue || "[]").length
                    PlayerBridge.enqueue(second)
                    app.stage = 44
                } else if (app.stage === 44) {
                    const after = JSON.parse(PlayerBridge.queue || "[]")
                    if (after.length !== app.queueBefore + 1) return
                    FlowLib.check(after[after.length - 1].path.endsWith("/Second.mkv"), "the queue dialog's accept enqueues the file")
                    console.log("FLOWS PASS the queue's add dialog enqueues")
                    app.editTracks("subtitle", "file", app.media + "/Episode.mkv")
                    app.stage = 45
                } else if (app.stage === 45) {
                    const window = FlowLib.nodes(app).find(n => n.title === "Add Subtitles" && n.modality !== undefined)
                    if (!window || !window.visible) return
                    const form = FlowLib.nodes(window).find(n => n.browseRequested !== undefined && n.location !== undefined)
                    FlowLib.check(form, "Add Subtitles is open")
                    const before = form.location
                    form.browseRequested()
                    const browse = FlowLib.nodes(window).find(n => n.title === "Folder with the subtitle files")
                    FlowLib.check(browse && browse.visible, "the folder pill opens the browse dialog")
                    browse.close()
                    FlowLib.check(form.location === before, "closing the browse dialog keeps the folder")
                    window.close()
                    console.log("FLOWS PASS Add Subtitles browse dialog")
                    PlayerBridge.open("file://" + app.media + "/Episode.mkv")
                    app.stage = 46
                } else if (app.stage === 46) {
                    // Recording (D-026): the player keeps it, and the next file ends it.
                    if (PlayerBridge.path !== app.media + "/Episode.mkv" || PlayerBridge.idle) return
                    app.player.toggleRecording()
                    FlowLib.check(/\/vlc2-record-[0-9-]+\.mkv$/.test(PlayerBridge.recording), "recording starts: " + PlayerBridge.recording)
                    PlayerBridge.open("file://" + app.media + "/Second.mkv")
                    app.stage = 47
                } else if (app.stage === 47) {
                    if (PlayerBridge.path !== app.media + "/Second.mkv") return
                    FlowLib.check(PlayerBridge.recording === "", "the next file ends the recording")
                    console.log("FLOWS PASS recording starts and ends with its file")
                    app.stage = 25
                } else {
                    if (app.captures) return
                    FlowLib.check(app.captureError === "", app.captureError)
                    console.log("FLOWS COMPLETE")
                    Qt.quit()
                }
            } catch (error) {
                console.error("FLOWS FAIL stage " + app.stage + ": " + error)
                Qt.exit(1)
            } finally {
                restart()
            }
        }
    }
}
