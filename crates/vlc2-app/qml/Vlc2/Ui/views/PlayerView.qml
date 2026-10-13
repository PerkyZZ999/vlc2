import QtQuick
import QtQuick.Dialogs
import Vlc2.Ui
import Vlc2.Video
import vlc2_app

// The player screen bound to the playback engine, with its shortcuts.
PlayerScreen {
    id: view

    readonly property Window window: Window.window

    // mpv accepts media only once the video item has its render context.
    property bool videoReady: false
    property var pending: AppContext.startMedia()
    // Another place to show the video in (the mini-player); null keeps it in this screen.
    property Item videoHost: null
    // Percent per press of the volume shortcuts.
    property real volumeStep: 5

    signal libraryRequested()
    signal networkStreamRequested()

    // Plays the first URL and queues the rest, as soon as the video item is ready.
    function play(urls) {
        if (!videoReady) {
            pending = urls
            return
        }
        urls.forEach((url, i) => i === 0 ? PlayerBridge.open(url) : PlayerBridge.enqueue(url))
    }

    function toggleFullscreen() {
        view.window.visibility === Window.FullScreen ? view.window.showNormal() : view.window.showFullScreen()
    }

    immersive: view.window.visibility === Window.FullScreen
    music: PlayerBridge.music
    caption: PlayerBridge.artist ? PlayerBridge.title + " - " + PlayerBridge.artist : PlayerBridge.title
    topBar.title: PlayerBridge.title || qsTr("VLC Media Player")
    topBar.fullscreen: view.window.visibility === Window.FullScreen
    topBar.onMoveRequested: view.window.startSystemMove()
    topBar.onMinimizeRequested: view.window.showMinimized()
    topBar.onMaximizeRequested: view.window.visibility === Window.Maximized ? view.window.showNormal() : view.window.showMaximized()
    topBar.onFullscreenRequested: toggleFullscreen()
    topBar.onCloseRequested: view.window.close()
    topBar.onSidebarRequested: view.libraryRequested()

    controls.position: PlayerBridge.position
    controls.duration: PlayerBridge.duration
    controls.playing: !PlayerBridge.paused && !PlayerBridge.idle
    controls.volume: PlayerBridge.volume
    controls.muted: PlayerBridge.muted
    controls.peaks: JSON.parse(PlayerBridge.waveform || "[]")
    controls.onSkipRequested: seconds => PlayerBridge.seekBy(seconds)
    controls.onPlayPauseRequested: PlayerBridge.togglePause()
    controls.onPreviousRequested: PlayerBridge.previous()
    controls.onNextRequested: PlayerBridge.next()
    controls.onSeekRequested: seconds => PlayerBridge.seek(seconds)
    controls.onVolumeRequested: percent => PlayerBridge.setVolume(percent)
    controls.onMuteRequested: PlayerBridge.setMuted(!PlayerBridge.muted)

    tracksPanel.tracks: JSON.parse(PlayerBridge.tracks || "[]")
    tracksPanel.audioDevices: JSON.parse(PlayerBridge.audioDevices || "[]")
    tracksPanel.onTrackSelected: (kind, id) => PlayerBridge.selectTrack(kind, id)
    tracksPanel.onAudioDeviceSelected: name => PlayerBridge.setAudioDevice(name)
    tracksPanel.onAddSubtitleRequested: subtitleDialog.open()

    MpvVideoItem {
        id: video

        parent: view.videoHost ?? view.videoFrame
        anchors.fill: parent
        mpvHandle: PlayerBridge.handle()
        onReady: {
            view.videoReady = true
            view.play(view.pending)
        }

        TapHandler {
            enabled: !view.videoHost
            gesturePolicy: TapHandler.ReleaseWithinBounds
            onTapped: view.panel !== "" ? view.panel = "" : PlayerBridge.togglePause()
            onDoubleTapped: view.toggleFullscreen()
        }
    }

    DropArea {
        anchors.fill: parent
        keys: ["text/uri-list"]
        onDropped: drop => view.play(drop.urls)
    }

    Shortcut { enabled: view.visible; sequence: AppContext.shortcut("open_network"); onActivated: view.networkStreamRequested() }
    Shortcut { enabled: view.visible; sequence: AppContext.shortcut("toggle_fullscreen"); onActivated: view.toggleFullscreen() }
    Shortcut {
        sequence: AppContext.shortcut("exit_fullscreen")
        enabled: view.immersive || view.panel !== ""
        onActivated: view.panel !== "" ? view.panel = "" : view.window.showNormal()
    }

    FileDialog {
        id: subtitleDialog

        title: qsTr("Add subtitle file")
        nameFilters: [qsTr("Subtitles (*.srt *.ass *.ssa *.vtt *.sub *.idx *.sup)"), qsTr("All files (*)")]
        onAccepted: PlayerBridge.addSubtitle(selectedFile)
    }
    Shortcut { enabled: view.visible; sequences: [AppContext.shortcut("show_time"), AppContext.shortcut("show_controls")]; onActivated: view.wake() }
    Shortcut { enabled: view.visible; sequence: AppContext.shortcut("play_pause"); onActivated: PlayerBridge.togglePause() }
    Shortcut { enabled: view.visible; sequence: AppContext.shortcut("stop"); onActivated: PlayerBridge.stop() }
    Shortcut { enabled: view.visible; sequence: AppContext.shortcut("next"); onActivated: PlayerBridge.next() }
    Shortcut { enabled: view.visible; sequence: AppContext.shortcut("previous"); onActivated: PlayerBridge.previous() }
    Shortcut { enabled: view.visible; sequence: AppContext.shortcut("seek_forward"); onActivated: PlayerBridge.seekBy(10) }
    Shortcut { enabled: view.visible; sequence: AppContext.shortcut("seek_backward"); onActivated: PlayerBridge.seekBy(-10) }
    Shortcut { enabled: view.visible; sequence: AppContext.shortcut("volume_up"); onActivated: PlayerBridge.setVolume(Math.min(200, PlayerBridge.volume + view.volumeStep)) }
    Shortcut { enabled: view.visible; sequence: AppContext.shortcut("volume_down"); onActivated: PlayerBridge.setVolume(Math.max(0, PlayerBridge.volume - view.volumeStep)) }
    Shortcut { enabled: view.visible; sequence: AppContext.shortcut("mute"); onActivated: PlayerBridge.setMuted(!PlayerBridge.muted) }
}
