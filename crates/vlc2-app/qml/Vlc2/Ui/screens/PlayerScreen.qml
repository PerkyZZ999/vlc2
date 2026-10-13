import QtQuick
import QtQuick.Shapes
import Vlc2.Ui

// Figma screens "Player" (247:445) and "Player - hide UI" (3328:11554): video
// inside a rounded frame. Docked, the bars sit above and below the frame;
// immersive, the frame fills the window and the bars float over it, sliding
// away after `hideDelay` without pointer activity.
Item {
    id: root

    property alias topBar: topBar
    property alias controls: controls
    property alias tracksPanel: tracksPanel
    default property alias video: videoArea.data
    property bool immersive: false
    property bool barsShown: true
    property int hideDelay: 3000
    // Track panel tab shown above the control bar: "" (closed), "video", "audio" or "subtitle".
    property string panel
    readonly property bool barsVisible: !immersive || barsShown

    // Shows the floating bars and restarts the hide countdown.
    function wake() {
        barsShown = true
        idle.restart()
    }

    implicitWidth: 1920
    implicitHeight: 1080
    onImmersiveChanged: wake()

    Timer {
        id: idle

        interval: root.hideDelay
        running: root.immersive && root.barsShown && root.panel === "" && !topHover.hovered && !controlsHover.hovered
        onTriggered: root.barsShown = false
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

        x: 10
        y: root.immersive ? 10 : topBar.height + 1
        width: root.width - 20
        height: root.height - y - (root.immersive ? 10 : controls.height)
    }

    // "Frame 312": everything around the video, with 9 px inner corners.
    Shape {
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

    TopBar {
        id: topBar

        y: root.barsVisible ? 0 : -height
        width: root.width
        overlay: root.immersive

        Behavior on y { NumberAnimation { duration: Theme.motionNormal; easing.type: Easing.OutCubic } }
        HoverHandler { id: topHover }
    }

    ControlBar {
        id: controls

        y: root.barsVisible ? root.height - height : root.height
        width: root.width
        overlay: root.immersive
        openPanel: root.panel
        onAudioRequested: root.panel = root.panel === "audio" ? "" : "audio"
        onSubtitlesRequested: root.panel = root.panel === "subtitle" ? "" : "subtitle"

        Behavior on y { NumberAnimation { duration: Theme.motionNormal; easing.type: Easing.OutCubic } }
        HoverHandler { id: controlsHover }
    }

    TracksPanel {
        id: tracksPanel

        x: root.width - width - 20
        y: controls.y - height - 20
        visible: root.panel !== ""
        tab: root.panel || "subtitle"
        onTabRequested: kind => root.panel = kind
    }
}
