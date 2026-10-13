import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Dialogs
import Vlc2.Ui
import Vlc2.Video
import vlc2_app

ApplicationWindow {
    id: window

    readonly property string scene: AppContext.scene()
    readonly property string screenshotPath: AppContext.screenshotPath()

    width: scene ? Math.max(1, sceneLoader.implicitWidth) : 1280
    height: scene ? Math.max(1, sceneLoader.implicitHeight) : 720
    minimumWidth: scene ? 0 : 960
    minimumHeight: scene ? 0 : 660
    visible: true
    flags: scene ? Qt.Window : Qt.Window | Qt.FramelessWindowHint
    color: scene ? "transparent" : Theme.bgA3
    title: PlayerBridge.title ? PlayerBridge.title + " - VLC" : "VLC"

    Component.onCompleted: Theme.dark = !AppContext.lightTheme()

    Loader {
        anchors.fill: parent
        active: !window.scene
        sourceComponent: PlayerScreen {
            id: player

            function toggleFullscreen() {
                window.visibility === Window.FullScreen ? window.showNormal() : window.showFullScreen()
            }

            immersive: window.visibility === Window.FullScreen
            music: PlayerBridge.music
            caption: PlayerBridge.artist ? PlayerBridge.title + " - " + PlayerBridge.artist : PlayerBridge.title
            topBar.title: PlayerBridge.title || qsTr("VLC Media Player")
            topBar.fullscreen: window.visibility === Window.FullScreen
            topBar.onMoveRequested: window.startSystemMove()
            topBar.onMinimizeRequested: window.showMinimized()
            topBar.onMaximizeRequested: window.visibility === Window.Maximized ? window.showNormal() : window.showMaximized()
            topBar.onFullscreenRequested: toggleFullscreen()
            topBar.onCloseRequested: window.close()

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
                anchors.fill: parent
                mpvHandle: PlayerBridge.handle()
                onReady: AppContext.startMedia().forEach(url => PlayerBridge.enqueue(url))

                TapHandler {
                    gesturePolicy: TapHandler.ReleaseWithinBounds
                    onTapped: player.panel !== "" ? player.panel = "" : PlayerBridge.togglePause()
                    onDoubleTapped: player.toggleFullscreen()
                }
            }

            DropArea {
                anchors.fill: parent
                keys: ["text/uri-list"]
                onDropped: drop => drop.urls.forEach((url, i) => i === 0 ? PlayerBridge.open(url) : PlayerBridge.enqueue(url))
            }

            Shortcut { sequence: AppContext.shortcut("open_network"); onActivated: networkDialog.show() }
            Shortcut { sequence: AppContext.shortcut("toggle_fullscreen"); onActivated: player.toggleFullscreen() }
            Shortcut {
                sequence: AppContext.shortcut("exit_fullscreen")
                enabled: player.immersive || player.panel !== ""
                onActivated: player.panel !== "" ? player.panel = "" : window.showNormal()
            }

            FileDialog {
                id: subtitleDialog

                title: qsTr("Add subtitle file")
                nameFilters: [qsTr("Subtitles (*.srt *.ass *.ssa *.vtt *.sub *.idx *.sup)"), qsTr("All files (*)")]
                onAccepted: PlayerBridge.addSubtitle(selectedFile)
            }
            Shortcut { sequences: [AppContext.shortcut("show_time"), AppContext.shortcut("show_controls")]; onActivated: player.wake() }
            Shortcut { sequence: AppContext.shortcut("play_pause"); onActivated: PlayerBridge.togglePause() }
            Shortcut { sequence: AppContext.shortcut("stop"); onActivated: PlayerBridge.stop() }
            Shortcut { sequence: AppContext.shortcut("next"); onActivated: PlayerBridge.next() }
            Shortcut { sequence: AppContext.shortcut("previous"); onActivated: PlayerBridge.previous() }
            Shortcut { sequence: AppContext.shortcut("seek_forward"); onActivated: PlayerBridge.seekBy(10) }
            Shortcut { sequence: AppContext.shortcut("seek_backward"); onActivated: PlayerBridge.seekBy(-10) }
            Shortcut { sequence: AppContext.shortcut("volume_up"); onActivated: PlayerBridge.setVolume(Math.min(200, PlayerBridge.volume + 5)) }
            Shortcut { sequence: AppContext.shortcut("volume_down"); onActivated: PlayerBridge.setVolume(Math.max(0, PlayerBridge.volume - 5)) }
            Shortcut { sequence: AppContext.shortcut("mute"); onActivated: PlayerBridge.setMuted(!PlayerBridge.muted) }
        }
    }

    ResizeBorder { enabled: !window.scene }

    Window {
        id: networkDialog

        width: 1048
        height: 631
        flags: Qt.Dialog | Qt.FramelessWindowHint
        modality: Qt.ApplicationModal
        transientParent: window
        color: "transparent"
        title: qsTr("Open Network Stream")
        onVisibleChanged: if (visible) requestActivate()

        Loader {
            anchors.fill: parent
            active: networkDialog.visible
            focus: true
            onLoaded: item.focusUrl()
            sourceComponent: OpenNetworkStream {
                focus: true
                onMoveRequested: networkDialog.startSystemMove()
                onCloseRequested: networkDialog.close()
                onAccepted: urls => {
                    urls.forEach((url, i) => i === 0 ? PlayerBridge.open(url) : PlayerBridge.enqueue(url))
                    networkDialog.close()
                }
                Keys.onEscapePressed: networkDialog.close()
            }
        }
    }

    // Single-component scenes for visual diffs (`vlc2 --scene X --screenshot out.png`).
    Rectangle {
        id: sceneFrame
        visible: !!window.scene
        width: sceneLoader.implicitWidth
        height: sceneLoader.implicitHeight
        color: AppContext.sceneBackground()
        Loader {
            id: sceneLoader
            active: !!window.scene
            source: window.scene ? Qt.resolvedUrl("scenes/" + window.scene + ".qml") : ""
        }
    }

    Timer {
        // Two frames are not always enough for text layout; wait a moment.
        interval: 400
        running: !!window.screenshotPath && sceneLoader.status === Loader.Ready
        onTriggered: sceneFrame.grabToImage(result => {
            if (!result.saveToFile(window.screenshotPath))
                console.error("cannot write", window.screenshotPath)
            Qt.exit(0)
        }, Qt.size(sceneFrame.width, sceneFrame.height))
    }
}
