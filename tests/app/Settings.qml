import QtQuick
import QtTest
import Vlc2.Ui
import vlc2_app
import "@UI_IMPORT@" as App
import @FLOWLIB@ as FlowLib

// Add File, Use the media library and Start in compact mode in the real Main.qml.
App.Main {
    id: app

    readonly property string media: @MEDIA@
    readonly property string loose: @LOOSE@
    readonly property string music: @MUSIC@
    readonly property string output: @OUTPUT@
    readonly property bool restartCheck: @RESTART@
    property bool spatialChecked: false
    readonly property string syslogIdentity: @SYSLOG@
    property int stage: 0
    property int ticks: 0
    property int captures: 0
    property string captureError: ""
    property var player
    property var library
    property int waitUntil: 0
    property real othersStart: 0
    property int revisionAtPlay: -1
    property var screen: null
    property real switchedAt: 0
    readonly property string fileManagerKey: "library/opening-files/apply-to-files-opened-from-the-file-manager"

    readonly property var audioPresets: player ? player.settingsPanel.optionsOf("audio/footer/default-preset") : []

    function checkPreset() {
        const panel = player.settingsPanel
        const key = "audio/footer/default-preset"
        const row = "audio/filters/2-pass"
        if (!restartCheck) {
            FlowLib.check(!audioPresets.includes("Studio"), "preset list starts empty")
            panel.set("subtitle/appearance/background-opacity", 0.6)
            FlowLib.check(panel.values["subtitle/appearance/background-opacity"] === 0.6, "opacity turns the box on")
            panel.set("subtitle/footer/default-preset", "Default")
            FlowLib.check(panel.values["subtitle/appearance/background-opacity"] === 0, "reset restores the default box")
            const revision = SettingsBridge.revision
            panel.set("audio/filters/equalizer", "Rock")
            FlowLib.check(SettingsBridge.revision === revision + 1, "one settings update for all bands")
            FlowLib.check(panel.values["audio/equalizer/60-hz"] === 0.7, "the panel reflects the Rock curve")
            panel.set("audio/filters/equalizer", "None")
            panel.set(row, true)
            player.savePreset("audio", "Studio")
            panel.set(row, false)
        }
        FlowLib.check(audioPresets.includes("Studio"), "saved audio preset is listed")
        panel.set(key, "Studio")
        FlowLib.check(SettingsBridge.value("audio/effects/two-pass") === "true", "preset restores the backing setting")
        const restoredRevision = SettingsBridge.revision
        SettingsBridge.setValue("audio/effects/two-pass", "true")
        FlowLib.check(SettingsBridge.revision === restoredRevision, "an unchanged value does not reapply settings")
        panel.set(key, "Default")
        FlowLib.check(SettingsBridge.value("audio/effects/two-pass") === "", "Default clears the backing setting")
        const defaultRevision = SettingsBridge.revision
        SettingsBridge.removeValue("audio/effects/two-pass")
        FlowLib.check(SettingsBridge.revision === defaultRevision, "removing an absent value does not reapply settings")
        console.log("SETTINGS PASS audio preset " + (restartCheck ? "after restart" : "save and restore"))
    }

    function looseTitles() {
        return JSON.parse(LibraryBridge.folder("vlc2:files", "title", "")).map(entry => entry.title)
    }

    function addFileRows() {
        return FlowLib.nodes(app).filter(n => n.actions && n.actions.some && n.actions.some(a => a.label === "Add File"))
            .map(menu => menu.actions.find(a => a.label === "Add File"))
    }

    function capture(name, item) {
        captures++
        FlowLib.check((item ?? app.library).grabToImage(result => {
            if (!result.saveToFile(output + "/settings-" + name + ".png"))
                app.captureError = "Could not save " + name
            app.captures--
        }), "capture started")
    }

    TestCase { id: input; name: "SettingsInput"; optional: true; when: false }

    Timer {
        interval: 150
        running: true
        repeat: false
        onTriggered: {
            try {
                FlowLib.check(++app.ticks < 480, "timeout at stage " + app.stage)
                // A grab renders later; change nothing until it is saved.
                if (app.captures) return
                if (app.stage === 0) {
                    app.player = FlowLib.nodes(app).find(n => n.videoReady !== undefined && n.browseGrid !== undefined)
                    app.library = FlowLib.nodes(app).find(n => typeof n.showPlaylistInfo === "function")
                    if (!app.player || !app.library || LibraryBridge.scanning) return
                    app.view = "library"
                    app.checkPreset()
                    if (app.restartCheck) {
                        // D-050: started hidden in the tray; its entries and a click bring it back.
                        const tray = FlowLib.nodes(app).find(n => n.menu !== undefined && n.tooltip !== undefined)
                        FlowLib.check(tray, "the tray icon exists")
                        if (tray.available) {
                            FlowLib.check(tray.visible && !app.visible, "Start minimized to the tray hides the window at start")
                        } else {
                            FlowLib.check(!tray.visible && app.visible, "with no tray available the window starts shown and no icon is made")
                            console.log("SETTINGS PASS no tray available: window shown, no icon")
                        }
                        const items = tray.menu.items
                        const labels = []
                        for (let i = 0; i < items.length; i++) if (items[i].text) labels.push(items[i].text)
                        FlowLib.check(labels.slice(1).join(",") === "Play,Previous,Next,Quit", "tray menu entries: " + labels)
                        if (!app.visible) {
                            items[0].triggered()
                            FlowLib.check(app.visible, "Show brings the window back")
                        }
                        FlowLib.check(items[0].text === "Hide", "the first entry hides a shown window")
                        items[0].triggered()
                        FlowLib.check(!app.visible && items[0].text === "Show", "Hide hides it")
                        tray.activated(3) // SystemTrayIcon.Trigger
                        FlowLib.check(app.visible, "a left click on the icon raises the window")
                        console.log("SETTINGS PASS tray start hidden, menu and click")
                        FlowLib.check(app.width === app.minimumWidth && app.height === app.minimumHeight,
                              "compact start opens at " + app.minimumWidth + " x " + app.minimumHeight + ", not " + app.width + " x " + app.height)
                        FlowLib.check(!app.library.libraryOn && !app.library.showHome, "library off survives restart")
                        app.stage = 10
                        return
                    }
                    FlowLib.check(app.height !== app.minimumHeight, "compact mode is off by default")
                    FlowLib.check(app.addFileRows().length > 0 && app.addFileRows().every(row => row.run), "Add File is active")
                    LibraryBridge.addFile("file://" + app.loose + "/Clip.mkv")
                    LibraryBridge.addFile("file://" + app.media + "/Episode.mkv")
                    FlowLib.check(JSON.stringify(app.looseTitles()) === JSON.stringify(["Clip.mkv"]),
                          "only the file outside the scanned folder joins Files: " + JSON.stringify(app.looseTitles()))
                    app.library.section = "videos"
                    app.stage++
                } else if (app.stage === 1) {
                    app.capture("add-file")
                    LibraryBridge.addFolder("file://" + app.music)
                    app.stage = 50
                } else if (app.stage === 50) {
                    // Album, track and disc orders use the tags read after the scan.
                    if (LibraryBridge.scanning) return
                    const order = key => JSON.parse(LibraryBridge.folder(app.music, key, "audio")).map(entry => entry.title).join(",")
                    FlowLib.check(order("album") === "Untagged.mp3,One.mp3,Two.mp3,Three.mp3", "album order: " + order("album"))
                    FlowLib.check(order("track") === "Two.mp3,Three.mp3,One.mp3,Untagged.mp3", "track order: " + order("track"))
                    FlowLib.check(order("disc-desc") === "Two.mp3,Three.mp3,One.mp3,Untagged.mp3", "disc order: " + order("disc-desc"))
                    app.library.section = "music"
                    app.library.folder = app.music
                    app.library.sortOrder = "album"
                    app.waitUntil = app.ticks + 4
                    app.stage++
                } else if (app.stage === 51) {
                    if (app.ticks < app.waitUntil) return
                    app.capture("album-order")
                    app.stage++
                } else if (app.stage === 52) {
                    app.library.folder = ""
                    app.library.sortOrder = "title"
                    app.library.section = "videos"
                    app.waitUntil = app.ticks + 2
                    app.stage = 53
                } else if (app.stage === 53) {
                    if (app.ticks < app.waitUntil) return
                    app.stage = 2
                } else if (app.stage === 2) {
                    app.library.section = "home"
                    SettingsBridge.setValue("library/metadata-artwork/use-the-media-library", "false")
                    SettingsBridge.setValue("interface/playback-controls/start-in-compact-mode", "true")
                    SettingsBridge.setValue("library/opening-files/only-allow-one-vlc-window", "true")
                    // From the next launch the log keeps everything (run.py reads it).
                    SettingsBridge.setValue("general/diagnostics/log-details", JSON.stringify("Everything"))
                    // The next launch also writes to the system log under this name (run.py reads it).
                    SettingsBridge.setValue("general/developer-options/write-to-the-system-log", "true")
                    SettingsBridge.setValue("general/developer-options/system-log-identity", JSON.stringify(app.syslogIdentity))
                    SettingsBridge.setValue("general/developer-options/system-log-facility", JSON.stringify("Local 3"))
                    // The next launch opens the statistics overlay from the start.
                    SettingsBridge.setValue("general/diagnostics/collect-playback-statistics", "true")
                    SettingsBridge.setValue("interface/notifications-and-system-tray/start-minimized-to-the-tray", "true")
                    // D-051: Spatial audio on, in its Figma default mode.
                    SettingsBridge.setValue("audio/effects/spatial-audio", "true")
                    app.stage++
                } else if (app.stage === 3) {
                    FlowLib.check(/\b(bs2b|sofalizer)=/.test(PlayerBridge.audioFilters), "Headphone virtualization reaches mpv: " + PlayerBridge.audioFilters)
                    SettingsBridge.setValue("audio/effects/spatial-audio-mode", JSON.stringify("Crossfeed"))
                    FlowLib.check(!app.library.libraryOn && app.library.section !== "home" && !app.library.showHome, "library off leaves Home " + [app.library.libraryOn, app.library.section, app.library.showHome])
                    FlowLib.check(app.addFileRows().every(row => !row.run), "Add File dims with the library off")
                    LibraryBridge.addFile("file://" + app.loose + "/Other.mkv")
                    FlowLib.check(JSON.stringify(app.looseTitles()) === JSON.stringify(["Clip.mkv"]), "Add File does nothing with the library off")
                    FlowLib.check(app.height !== app.minimumHeight, "compact mode waits for the next launch")
                    app.capture("library-off")
                    app.stage++
                } else if (app.stage === 4) {
                    if (PlayerBridge.audioFilters.includes("crossfeed")) {
                        SettingsBridge.setValue("audio/effects/spatial-audio", "false")
                        app.spatialChecked = true
                    }
                    FlowLib.check(app.spatialChecked, "the Crossfeed mode reaches mpv: " + PlayerBridge.audioFilters)
                    app.view = "player"
                    SettingsBridge.setValue("interface/notifications-and-system-tray/show-a-popup-when-the-track-changew", JSON.stringify("Always"))
                    // run.py asks mpv for its filters over IPC while this file plays.
                    SettingsBridge.setValue("video/deinterlacing/method", JSON.stringify("Yadif"))
                    PlayerBridge.open("file://" + app.media + "/Episode.mkv")
                    app.stage++
                } else if (app.stage === 5) {
                    if (PlayerBridge.path !== app.media + "/Episode.mkv" || PlayerBridge.position < 0.3) return
                    PlayerBridge.setPaused(true)
                    app.waitUntil = app.ticks + 6
                    app.stage++
                } else if (app.stage === 6) {
                    if (app.ticks < app.waitUntil) return
                    app.capture("statistics-off", app.player)
                    app.player.panel = "playback"
                    app.stage++
                } else if (app.stage === 7) {
                    const panel = app.player.playbackPanel
                    if (panel.opacity < 1) return
                    const toggle = FlowLib.nodes(panel).find(n => n.x === 312 && n.y === 123 && n.checked !== undefined)
                    FlowLib.check(toggle && toggle.enabled, "Show Statistics is active")
                    input.mouseClick(toggle, toggle.width / 2, toggle.height / 2, Qt.LeftButton, Qt.NoModifier, 0)
                    FlowLib.check(panel.statistics && toggle.checked, "the switch turns statistics on")
                    app.player.panel = ""
                    app.waitUntil = app.ticks + 8
                    app.stage++
                } else if (app.stage === 8) {
                    if (app.ticks < app.waitUntil) return
                    app.capture("statistics-on", app.player)
                    app.stage = 60
                } else if (app.stage === 60) {
                    // "Show thumbnail while scrubbing" (on by default): pointing at the bar asks for a picture.
                    const bar = app.player.controls.seekBar
                    FlowLib.check(bar.previews, "previews are on by default")
                    input.mouseMove(bar, bar.width * 0.6, bar.height / 2, -1)
                    input.mouseMove(bar, bar.width * 0.6 + 1, bar.height / 2, -1)
                    app.stage++
                } else if (app.stage === 61) {
                    const bar = app.player.controls.seekBar
                    if (PlayerBridge.scrubPicture === "") return
                    FlowLib.check(PlayerBridge.scrubPicture.endsWith("/060.jpg"), "the picture of 60 %: " + PlayerBridge.scrubPicture)
                    const preview = FlowLib.nodes(bar).find(n => n.sourceSize !== undefined && n.asynchronous === true)
                    if (preview.status !== Image.Ready) return
                    FlowLib.check(preview.visible && preview.width === 160 && preview.height === 90, "the bubble shows it at 160 x 90")
                    app.capture("scrub-thumbnail", app.player)
                    app.stage++
                } else if (app.stage === 62) {
                    SettingsBridge.setValue("playback/seeking/show-thumbnail-while-scrubbing", "false")
                    const bar = app.player.controls.seekBar
                    FlowLib.check(!bar.previews, "the switch turns previews off")
                    const preview = FlowLib.nodes(bar).find(n => n.sourceSize !== undefined && n.asynchronous === true)
                    FlowLib.check(!preview.visible, "no picture with previews off")
                    SettingsBridge.setValue("playback/seeking/show-thumbnail-while-scrubbing", "true")
                    input.mouseMove(app.player, 10, 10, -1)
                    app.stage = 70
                } else if (app.stage === 70) {
                    // "Pause when another app uses audio" (D-041): off by default, then on with run.py's fake pactl.
                    FlowLib.check(SettingsBridge.value("playback/startup/pause-when-another-app-uses-audio") === "", "the row starts unset (off)")
                    PlayerBridge.open("file://" + app.loose + "/Long.mkv")
                    SettingsBridge.setValue("playback/startup/pause-when-another-app-uses-audio", "true")
                    app.othersStart = Date.now()
                    app.stage++
                } else if (app.stage === 71) {
                    const elapsed = (Date.now() - app.othersStart) / 1000
                    if (elapsed < 2) return
                    // A system sound for 4 s and a 1.2 s song blip leave playback alone.
                    FlowLib.check(!PlayerBridge.paused, "still playing at " + elapsed.toFixed(1) + " s")
                    if (elapsed < 9.6) return
                    app.stage++
                } else if (app.stage === 72) {
                    const elapsed = (Date.now() - app.othersStart) / 1000
                    if (!PlayerBridge.paused) {
                        FlowLib.check(elapsed < 11, "another app's music pauses within 2 s")
                        return
                    }
                    FlowLib.check(elapsed >= 9.6, "paused at " + elapsed.toFixed(1) + " s, before 2 s of music")
                    app.capture("paused-for-other-app", app.player)
                    app.stage++
                } else if (app.stage === 73) {
                    // The other app stops at 11 s; playback stays paused.
                    if ((Date.now() - app.othersStart) / 1000 < 12.5) return
                    FlowLib.check(PlayerBridge.paused, "playback does not resume by itself")
                    SettingsBridge.setValue("playback/startup/pause-when-another-app-uses-audio", "false")
                    PlayerBridge.setPaused(false)
                    app.stage = 74
                } else if (app.stage === 74) {
                    // Progress saves every 5 s while playing must not refresh the library views (N-001,
                    // a dropped frame each time); pausing saves once and refreshes them.
                    if (PlayerBridge.paused) return
                    app.revisionAtPlay = LibraryBridge.revision
                    app.othersStart = Date.now()
                    app.stage++
                } else if (app.stage === 75) {
                    FlowLib.check(!PlayerBridge.paused, "playback continues while progress is saved")
                    FlowLib.check(LibraryBridge.revision === app.revisionAtPlay,
                          "library views refreshed during playback (revision " + app.revisionAtPlay + " -> " + LibraryBridge.revision + ")")
                    if ((Date.now() - app.othersStart) / 1000 < 6.5) return
                    PlayerBridge.setPaused(true)
                    app.stage++
                } else if (app.stage === 76) {
                    if ((Date.now() - app.othersStart) / 1000 > 9)
                        FlowLib.check(false, "pausing did not refresh the library views")
                    if (LibraryBridge.revision === app.revisionAtPlay) return
                    console.log("FLOWS PASS progress saves stay quiet while playing and refresh on pause")
                    // The tracks panel inside the player screen lists the playing file's tracks.
                    app.screen = FlowLib.nodes(app).find(n => typeof n.panel === "string" && n.controls !== undefined && n.autoHide !== undefined && n.immersive !== undefined)
                    FlowLib.check(app.screen, "player screen is present")
                    app.screen.panel = "video"
                    app.stage = 77
                } else if (app.stage === 77) {
                    const panel = FlowLib.nodes(app.screen).find(n => n.audioDevices !== undefined && n.tab !== undefined && n.split !== undefined)
                    FlowLib.check(panel, "tracks panel is present")
                    if (panel.tab !== "video") return
                    const embedded = panel.embedded
                    FlowLib.check(embedded && embedded.length > 0 && embedded.every(track => track.kind === "video"),
                          "tracks panel lists the video tracks (embedded: " + JSON.stringify(embedded) + ", shown: " + JSON.stringify(panel.shown) + ")")
                    app.screen.panel = ""
                    console.log("FLOWS PASS the player's tracks panel lists the playing file's tracks")
                    app.stage = 20
                } else if (app.stage === 20) {
                    const dialog = FlowLib.nodes(app).find(n => n.title === "Settings" && typeof n.show === "function")
                    dialog.show()
                    app.stage++
                } else if (app.stage === 21) {
                    const page = FlowLib.nodes(app).find(n => n.category !== undefined && n.live === true)
                    if (!page) return
                    page.category = "Interface"
                    app.stage++
                } else if (app.stage === 22) {
                    const row = FlowLib.nodes(app).find(n => n.row && n.row.key === "interface/window/keep-window-above-other-windows")
                    if (!row) return
                    FlowLib.check(row.dropped && row.opacity === 0.5, "a dropped row is dimmed")
                    FlowLib.check(FlowLib.nodes(row).some(n => n.sourceComponent !== undefined && !n.enabled), "its control does not react")
                    const tip = FlowLib.nodes(row).find(n => n.delay === 400 && n.text !== undefined)
                    FlowLib.check(tip.text.includes("Wayland does not let"), "its tip says why: " + tip.text)
                    FlowLib.check(FlowLib.nodes(app).filter(n => n.row && n.row.key === "interface/playback-controls/start-in-compact-mode").every(n => !n.dropped && n.opacity === 1),
                          "working rows stay as they were")
                    app.capture("dropped-row", FlowLib.nodes(app).find(n => n.category !== undefined && n.live === true))
                    FlowLib.nodes(app).find(n => n.category !== undefined && n.live === true).category = "Video"
                    app.stage = 30
                } else if (app.stage === 30) {
                    app.capture("deinterlacing", FlowLib.nodes(app).find(n => n.category !== undefined && n.live === true))
                    FlowLib.nodes(app).find(n => n.category !== undefined && n.live === true).category = "Library"
                    app.stage = 31
                } else if (app.stage === 31) {
                    // "Apply to files opened from the file manager": Figma dims it; here it is a normal row (D-044).
                    const row = FlowLib.nodes(app).find(n => n.row && n.row.key === app.fileManagerKey && n.dropped !== undefined)
                    FlowLib.check(row && row.opacity === 1 && row.enabled, "the file-manager row is usable")
                    app.capture("file-manager-off", FlowLib.nodes(app).find(n => n.category !== undefined && n.live === true))
                    app.stage = 32
                } else if (app.stage === 32) {
                    if (app.captures > 0) return  // the grab happens on a later frame
                    SettingsBridge.setValue(app.fileManagerKey, "true")
                    app.switchedAt = Date.now()
                    app.stage = 33
                } else if (app.stage === 33) {
                    if (Date.now() - app.switchedAt < 800) return  // the switch finishes its animation
                    app.capture("file-manager-on", FlowLib.nodes(app).find(n => n.category !== undefined && n.live === true))
                    app.stage = 34
                } else if (app.stage === 34) {
                    if (app.captures > 0) return
                    SettingsBridge.setValue(app.fileManagerKey, "false")
                    // W-061: the empty add-ons list says nothing is installed.
                    FlowLib.nodes(app).find(n => n.category !== undefined && n.live === true).category = "Extensions"
                    app.stage = 35
                } else if (app.stage === 35) {
                    const page = FlowLib.nodes(app).find(n => n.category !== undefined && n.live === true)
                    const empty = FlowLib.nodes(page).find(n => n.text === "None installed")
                    if (!empty) return
                    FlowLib.check(empty.visible && empty.color.toString() === Theme.fgA2.toString(), "the add-ons list says None installed")
                    app.capture("add-ons-empty", page)
                    console.log("SETTINGS PASS the empty add-ons list says None installed")
                    app.stage = 36
                } else if (app.stage === 36) {
                    if (app.captures > 0) return
                    app.stage = 23
                } else if (app.stage === 23) {
                    FlowLib.nodes(app).find(n => n.title === "Settings" && typeof n.show === "function").close()
                    app.stage = 10
                } else if (app.stage === 10) {
                    if (app.restartCheck) {
                        const stats = FlowLib.nodes(app).find(n => n.statistics !== undefined && n.sleepTimers !== undefined)
                        FlowLib.check(stats && stats.statistics, "Collect playback statistics opens the statistics overlay at start")
                        app.capture("compact-start")
                        app.stage = 11
                        return
                    }
                    app.stage = 14
                } else if (app.stage === 11) {
                    SettingsBridge.setValue("library/metadata-artwork/use-the-media-library", "true")
                    app.stage++
                } else if (app.stage === 12) {
                    FlowLib.check(app.library.libraryOn, "library turns back on")
                    if (LibraryBridge.scanning) return
                    app.library.section = "home"
                    FlowLib.check(app.library.showHome, "Home returns with the library")
                    app.capture("library-on")
                    app.stage++
                } else if (app.stage === 13 && app.restartCheck) {
                    // run.py launches the app again with Other.mkv; it plays in this window.
                    if (PlayerBridge.path !== app.loose + "/Other.mkv") return
                    FlowLib.check(app.view === "player", "the handed file shows the player")
                    app.stage = 14
                } else {
                    FlowLib.check(app.captureError === "", app.captureError)
                    console.log("SETTINGS PASS " + (app.restartCheck ? "compact start, library back on" : "Add File, library off"))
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
