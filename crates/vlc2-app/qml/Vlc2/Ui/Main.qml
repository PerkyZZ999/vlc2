import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Dialogs
import Vlc2.Ui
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

    SettingsEffects { id: effects }

    // General settings: Dark, Light or System, and the accent preset. Scenes keep Figma's look.
    readonly property int themeChoice: scene ? 0 : effects.stored("general/appearance/theme", 0)
    Binding {
        target: Theme
        property: "dark"
        value: !AppContext.lightTheme() && AppContext.sceneVariant() !== "light" && (window.themeChoice === 2 ? Qt.styleHints.colorScheme !== Qt.Light : window.themeChoice === 0)
    }
    Binding {
        target: Theme
        property: "accent"
        when: !window.scene
        value: window.scene ? 0 : effects.stored("general/appearance/accent-color", 0)
    }
    Shortcut {
        enabled: !window.scene
        sequence: AppContext.shortcut("open_settings")
        onActivated: settingsDialog.show()
    }

    signal playRequested(var urls)

    // Shows the player and plays `urls` there.
    function play(urls) {
        view = "player"
        playRequested(urls)
    }

    // "player" or "library"
    property string view: AppContext.startMedia().length > 0 ? "player" : "library"

    Loader {
        anchors.fill: parent
        active: !window.scene
        sourceComponent: Item {
            PlayerView {
                id: playerView

                anchors.fill: parent
                visible: window.view === "player"
                videoHost: libraryView.miniPlayer.visible ? libraryView.miniPlayer.videoSlot : null
                volumeStep: Math.max(1, Number(effects.stored("audio/volume/volume-step", 5)) || 5)
                // The "Hide after" slider runs from 0 to 10 s.
                hideDelay: Math.max(500, effects.stored("interface/playback-controls/hide-after", 0.3) * 10000)
                onVideoReadyChanged: effects.apply()

                // "Start videos in fullscreen": once per file.
                Connections {
                    target: PlayerBridge

                    property string started

                    function onMediaChanged() {
                        if (PlayerBridge.path === started || PlayerBridge.music || PlayerBridge.idle)
                            return
                        started = PlayerBridge.path
                        if (effects.stored("video/output/start-videos-in-fullscreen", false) && window.view === "player")
                            window.showFullScreen()
                    }
                }
                onLibraryRequested: window.view = "library"
                onNetworkStreamRequested: networkDialog.show()
            }

            LibraryView {
                id: libraryView

                anchors.fill: parent
                visible: window.view === "library"
                onPlayerRequested: window.view = "player"
                onPlayRequested: paths => window.play(paths)
                onNewPlaylistRequested: files => {
                    playlistDialog.files = files
                    playlistDialog.show()
                }
            }

            Connections {
                target: window
                function onPlayRequested(urls) { playerView.play(urls) }
            }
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
                onAccepted: (urls, playlistName) => {
                    if (playlistName !== "")
                        LibraryBridge.createPlaylist(playlistName, JSON.stringify(urls))
                    window.play(urls)
                    networkDialog.close()
                }
                Keys.onEscapePressed: networkDialog.close()
            }
        }
    }

    // First run: welcome, theme and accent, shortcuts.
    Window {
        id: onboardingDialog

        width: 1090
        height: 759
        flags: Qt.Dialog | Qt.FramelessWindowHint
        modality: Qt.ApplicationModal
        transientParent: window
        color: "transparent"
        title: qsTr("Welcome to VLC")
        visible: !window.scene && !SettingsBridge.onboardingDone()

        Loader {
            anchors.fill: parent
            active: onboardingDialog.visible
            sourceComponent: Onboarding {
                id: firstRun

                folder: SettingsBridge.defaultMediaFolder()
                theme: window.themeChoice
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
                    onAccepted: firstRun.folder = decodeURIComponent(selectedFolder.toString().replace(/^file:\/\//, ""))
                }
            }
        }
    }

    Window {
        id: settingsDialog

        width: 1048
        height: 865
        flags: Qt.Dialog | Qt.FramelessWindowHint
        transientParent: window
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
                onMoveRequested: settingsDialog.startSystemMove()
                onCloseRequested: settingsDialog.close()
                Keys.onEscapePressed: settingsDialog.close()
            }
        }
    }

    Window {
        id: playlistDialog

        // Files the dialog starts with.
        property var files: []

        width: 713
        height: 589
        flags: Qt.Dialog | Qt.FramelessWindowHint
        modality: Qt.ApplicationModal
        transientParent: window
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
                    LibraryBridge.createPlaylist(name, JSON.stringify(files))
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
