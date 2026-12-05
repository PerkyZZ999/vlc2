pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Effects
import QtQuick.Shapes
import Vlc2.Ui

// Figma screens "Player" (247:445), "Player - hide UI" (3328:11554) and
// "Player - Music" (4767:23726). Video sits in a rounded frame: docked, the bars
// are above and below the frame; immersive, the frame fills the window and the
// bars float over it, sliding away after `hideDelay` without pointer activity.
// Music shows the `video` item (the cover art) as a rounded square over a
// blurred copy of itself, with `caption` underneath.
Item {
    id: root

    property alias topBar: topBar
    property alias controls: controls
    property alias tracksPanel: tracksPanel
    property alias queuePanel: queuePanel
    property alias playbackPanel: playbackPanel
    property alias settingsPanel: settingsPanel
    property alias browser: browser
    // The library slid in beside the player from the title bar's sidebar button.
    property bool browserOpen: false
    default property alias video: videoArea.data
    readonly property Item videoFrame: videoArea
    // Room the bars and frame take around the picture, for fitting the window to a video.
    readonly property size chrome: Qt.size(width - videoArea.width, height - videoArea.height)
    property bool immersive: false
    // The video sits in a rounded frame between the bars (247:445); without it, it runs under
    // translucent bars, as in the light player (2425:13624, D-022).
    property bool framed: Theme.dark
    property bool music: false
    property string caption
    // Name of a file that could not be played, and why; shown in place of the picture.
    property string failed
    property string failedReason
    property bool barsShown: true
    // Whether pointer activity brings the floating bars back.
    property bool wakes: true
    property int hideDelay: 3000
    // Opacity of the floating bars ("Fullscreen controls opacity").
    property real floatingOpacity: 1
    // Whether the floating bars slide away at all.
    property bool autoHide: true
    // Panel shown above the control bar: "" (closed), a track tab ("video", "audio", "subtitle"), "queue", "playback" or the settings of a kind ("video-settings", "audio-settings", "subtitle-settings").
    property string panel
    readonly property bool barsVisible: !immersive || barsShown

    // A right-click anywhere on the screen, also beside the cover art of a song.
    signal contextMenuRequested(point position)

    // Shows the floating bars and restarts the hide countdown.
    // Opens the side panel `name`, or closes it when it is the one open.
    function togglePanel(name) {
        panel = panel === name ? "" : name
    }

    function wake() {
        barsShown = wakes
        idle.restart()
    }

    implicitWidth: 1920
    implicitHeight: 1080
    onImmersiveChanged: wake()

    Timer {
        id: idle

        interval: root.hideDelay
        running: root.immersive && root.autoHide && root.barsShown && root.panel === "" && !topHover.hovered && !controlsHover.hovered
        onTriggered: root.barsShown = false
    }

    TapHandler {
        acceptedButtons: Qt.RightButton
        onTapped: point => root.contextMenuRequested(point.position)
    }

    HoverHandler {
        // Qt re-delivers hover while the scene animates; only real movement counts.
        property point last

        cursorShape: root.barsVisible ? Qt.ArrowCursor : Qt.BlankCursor
        onPointChanged: {
            if (point.position !== last)
                root.wake()
            last = point.position
        }
    }

    Item {
        id: videoArea

        x: root.music ? art.x : root.framed ? 10 : 0
        y: root.music ? art.y : !root.framed ? 0 : root.immersive ? 10 : topBar.height + 1
        width: root.music ? art.width : root.width - 2 * x
        height: root.music ? art.height : !root.framed ? root.height : root.height - y - (root.immersive ? 10 : controls.height)
    }

    // "Frame 312": everything around the video, with 9 px inner corners.
    Shape {
        visible: !root.music && root.framed
        preferredRendererType: Shape.CurveRenderer

        ShapePath {
            strokeWidth: -1
            fillColor: Theme.bgA3
            fillRule: ShapePath.OddEvenFill

            PathRectangle { width: root.width; height: root.height }
            PathRectangle {
                x: videoArea.x
                y: videoArea.y
                width: videoArea.width
                height: videoArea.height
                radius: 9
            }
        }
    }

    Item {
        id: musicView

        // Figma: cover, caption and the three gaps around them share the space
        // between the bars; at 1080p the cover is 738x737 and the gaps 73.3 px.
        readonly property real space: controls.y - topBar.height - captionText.height
        readonly property real side: space * 737 / 957
        readonly property real gap: (space - side) / 3

        anchors.fill: parent
        visible: root.music

        Rectangle {
            anchors.fill: parent
            color: Theme.bgA3
        }

        ShaderEffectSource {
            id: cover

            sourceItem: videoArea
            hideSource: root.music
            visible: false
        }

        ShaderEffectSource {
            x: -16
            y: (root.height - height) / 2
            width: root.width + 32
            height: width
            sourceItem: videoArea
            layer.enabled: true
            layer.effect: MultiEffect {
                blurEnabled: true
                blur: 1
                blurMax: 40
            }
        }

        RoundRect {
            id: artMask

            width: art.width
            height: art.height
            radius: 20
            color: "black"
            visible: false
            layer.enabled: true
        }

        // Figma: drop shadow, white 3 %, blur 90.5, no offset. Measured on the
        // Figma render, it reaches as far as a shadow spread by that radius.
        RectangularShadow {
            x: art.x
            y: art.y
            width: art.width
            height: art.height
            radius: 20
            spread: 90.5
            blur: 120
            color: Theme.coverGlow
        }

        MultiEffect {
            id: art

            x: Math.round((root.width - width) / 2)
            y: topBar.height + musicView.gap
            width: Math.round(musicView.side * 738 / 737)
            height: musicView.side
            source: cover
            autoPaddingEnabled: false
            maskEnabled: true
            maskSource: artMask
        }

        UiText {
            id: captionText

            x: (root.width - width) / 2
            y: art.y + art.height + musicView.gap
            text: root.caption
            color: Theme.fgA1
            font.pixelSize: 24
            font.weight: Font.Medium
        }
    }

    Column {
        x: videoArea.x + (videoArea.width - width) / 2
        y: videoArea.y + (videoArea.height - height) / 2
        visible: root.failed !== ""
        spacing: 10

        Icon {
            anchors.horizontalCenter: parent.horizontalCenter
            width: 32
            height: 32
            name: "info"
            color: Theme.fgA3
        }
        UiText {
            anchors.horizontalCenter: parent.horizontalCenter
            text: qsTr("This file cannot be played")
            color: Theme.fg2
            font.pixelSize: 16
            font.weight: Font.Medium
        }
        UiText {
            anchors.horizontalCenter: parent.horizontalCenter
            width: Math.min(implicitWidth, videoArea.width - 80)
            text: root.failedReason ? qsTr("%1: %2").arg(root.failed).arg(root.failedReason) : root.failed
            color: Theme.fgA3
            elide: Text.ElideMiddle
            font.pixelSize: 14
        }
    }

    // The video blurred under whatever floats over it; music mode has its own backdrop.
    component Blurred: Backdrop {
        required property Item over

        x: over.x
        y: over.y
        width: over.width
        height: over.height
        visible: over.visible && !root.music
        opacity: over.opacity
        source: videoArea
        origin: Qt.point(x - videoArea.x, y - videoArea.y)
    }

    Blurred { over: topBar; visible: root.immersive && !root.music }
    Blurred { over: controls; visible: root.immersive && !root.music }
    Blurred { over: tracksPanel; radius: 10; shadow: true }
    Blurred { over: queuePanel; radius: 10; shadow: true }
    Blurred { over: playbackPanel; radius: 10; shadow: true }
    Blurred { over: settingsPanel; radius: 10; shadow: true }
    Blurred {
        over: browser
        x: browser.x + 50
        width: 377
        visible: browser.x > -browser.width && !root.music
    }

    TopBar {
        id: topBar

        y: root.barsVisible ? 0 : -height
        width: root.width
        overlay: root.immersive || !root.framed
        sidebarOpen: root.browserOpen
        opacity: root.immersive ? root.floatingOpacity : 1

        Behavior on y { NumberAnimation { duration: Theme.motionNormal; easing.type: Easing.OutCubic } }
        HoverHandler { id: topHover }
    }

    ControlBar {
        id: controls

        y: root.barsVisible ? root.height - height : root.height
        width: root.width
        overlay: root.immersive || root.music || !root.framed
        music: root.music
        opacity: root.immersive ? root.floatingOpacity : 1
        openPanel: root.panel
        onAudioRequested: root.togglePanel("audio")
        onSubtitlesRequested: root.togglePanel("subtitle")
        onPlaylistRequested: root.togglePanel("queue")
        onSettingsRequested: root.togglePanel("playback")

        Behavior on y { NumberAnimation { duration: Theme.motionNormal; easing.type: Easing.OutCubic } }
        HoverHandler { id: controlsHover }
    }

    TracksPanel {
        id: tracksPanel

        readonly property bool panelOpen: ["video", "audio", "subtitle"].includes(root.panel)

        x: root.width - width - 20
        y: controls.y - height - 20
        opacity: panelOpen ? 1 : 0
        visible: opacity > 0

        Behavior on opacity { NumberAnimation { duration: Theme.motionFast; easing.type: Easing.OutCubic } }

        // Keeps its tab while it fades out.
        Binding on tab { when: tracksPanel.panelOpen; value: root.panel; restoreMode: Binding.RestoreNone }
        onTabRequested: kind => root.panel = kind
    }

    QueuePanel {
        id: queuePanel

        x: root.width - width - 20
        y: topBar.height + 20
        height: controls.y - 20 - y
        opacity: root.panel === "queue" ? 1 : 0
        visible: opacity > 0

        Behavior on opacity { NumberAnimation { duration: Theme.motionFast; easing.type: Easing.OutCubic } }
    }

    PlayerBrowser {
        id: browser

        x: root.browserOpen ? 0 : -width - 10
        y: topBar.height
        height: controls.y - y
        visible: x > -width

        Behavior on x { NumberAnimation { duration: Theme.motionNormal; easing.type: Easing.OutCubic } }
    }

    PlaybackPanel {
        id: playbackPanel

        x: root.width - width - 20
        y: topBar.height + 20
        height: controls.y - 20 - y
        opacity: root.panel === "playback" ? 1 : 0
        visible: opacity > 0

        Behavior on opacity { NumberAnimation { duration: Theme.motionFast; easing.type: Easing.OutCubic } }
        onTabRequested: kind => root.panel = kind + "-settings"
    }

    SettingsPanel {
        id: settingsPanel

        readonly property bool shown: root.panel.endsWith("-settings")

        x: root.width - width - 20
        y: topBar.height + 20
        height: controls.y - 20 - y
        opacity: shown ? 1 : 0
        visible: opacity > 0

        Behavior on opacity { NumberAnimation { duration: Theme.motionFast; easing.type: Easing.OutCubic } }

        Binding on kind { when: settingsPanel.shown; value: root.panel.replace("-settings", ""); restoreMode: Binding.RestoreNone }
        onTabRequested: kind => root.panel = kind === "playback" ? kind : kind + "-settings"
    }
}
