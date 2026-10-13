import QtQuick
import QtQuick.Controls
import Vlc2.Ui
import Vlc2.Video
import vlc2_app

ApplicationWindow {
    id: window

    readonly property string scene: AppContext.scene()
    readonly property string screenshotPath: AppContext.screenshotPath()

    width: scene ? Math.max(1, sceneLoader.implicitWidth) : 1280
    height: scene ? Math.max(1, sceneLoader.implicitHeight) : 720
    visible: true
    color: scene ? "transparent" : Theme.bgB2
    title: PlayerBridge.title ? PlayerBridge.title + " - VLC" : "VLC"

    Component.onCompleted: Theme.dark = !AppContext.lightTheme()

    // Player shell placeholder; slice S1 replaces it with the Figma player screens.
    Loader {
        anchors.fill: parent
        active: !window.scene
        sourceComponent: Item {
            MpvVideoItem {
                anchors.fill: parent
                mpvHandle: PlayerBridge.handle()
                onReady: {
                    const media = AppContext.startMedia()
                    if (media)
                        PlayerBridge.open(media)
                }
            }
            TapHandler { onTapped: PlayerBridge.togglePause() }
            Label {
                anchors { left: parent.left; bottom: parent.bottom; margins: 12 }
                color: PlayerBridge.error ? "#E05555" : Theme.accentMain
                text: PlayerBridge.error || (PlayerBridge.position.toFixed(1) + " / " + PlayerBridge.duration.toFixed(1))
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
