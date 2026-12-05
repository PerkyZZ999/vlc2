import QtQuick
import QtQuick.Shapes
import Vlc2.Ui
import "SliderKeys.js" as SliderKeys

// Figma component "volume" (244:184): a wedge that fills up to 200 %.
// The outlines and the fill width of each variant (`percents`, `widths`) are Figma's.
Item {
    id: root

    property real volume: 100
    // Level the arrows change. Stays the real volume while `volume` draws 0 for mute.
    property real level: volume
    // Percent per arrow key, the same step as the volume shortcuts.
    property real step: 5
    // The stops: a percent and its fill width in px.
    readonly property list<real> percents: [0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 150, 200]
    readonly property list<real> widths: [1, 7, 14, 20, 26, 33, 41, 48, 53, 58, 63, 75, 88]
    readonly property real fillWidth: interpolate(Math.max(0, Math.min(200, volume)), percents, widths)

    // Piecewise-linear lookup of `value` in the stops `from`, read off the stops `to`.
    function interpolate(value: real, from: list<real>, to: list<real>): real {
        const i = Math.max(1, from.findIndex(stop => stop >= value))
        return to[i - 1] + (value - from[i - 1]) / (from[i] - from[i - 1]) * (to[i] - to[i - 1])
    }

    signal volumeRequested(real percent)

    implicitWidth: 88
    implicitHeight: 28

    // Drawn at 4x and box-filtered down for Figma's edge coverage (see Icon).
    // The wedge overhangs the 88x28 box by 1 px on three sides.
    Item {
        y: -1
        width: 92
        height: 32

        layer.enabled: true
        layer.smooth: true
        layer.mipmap: true
        layer.textureSize: Qt.size(width * 4, height * 4)

        Shape {
            y: 1
            preferredRendererType: Shape.CurveRenderer

            ShapePath {
                strokeWidth: -1
                fillColor: Theme.volumeTrack

                PathSvg { path: "M3.59756 19.3638C1.55468 19.1572 0 17.4374 0 15.3841L0 12.6159C0 10.5626 1.55467 8.84279 3.59756 8.6362L85.6982 0.333893C87.4654 0.155189 89 1.54247 89 3.31867L89 24.6813C89 26.4575 87.4654 27.8448 85.6982 27.6661L3.59756 19.3638Z" }
            }
        }

        Item {
            width: root.fillWidth
            height: 30
            clip: true

            Shape {
                x: 1.5
                y: 2.5
                preferredRendererType: Shape.CurveRenderer

                ShapePath {
                    id: level

                    readonly property string outline: "M1.79183 16.1875C0.773415 16.0809 0 15.2223 0 14.1984L0 10.8016C0 9.77762 0.773416 8.91904 1.79183 8.81246L83.7918 0.231086C84.9723 0.107549 86 1.03331 86 2.22022L86 22.7798C86 23.9667 84.9723 24.8924 83.7918 24.7689L1.79183 16.1875Z"

                    strokeWidth: -1
                    fillGradient: LinearGradient {
                        x1: -2.5
                        y1: 12.5
                        x2: 87.5
                        y2: 12.5

                        GradientStop { position: 0; color: Theme.volumeLow }
                        GradientStop { position: 0.5788; color: Theme.volumeMid }
                        GradientStop { position: 0.7924; color: Theme.volumeHigh }
                        GradientStop { position: 1; color: Theme.volumeOver }
                    }

                    PathSvg { path: level.outline }
                }

                ShapePath {
                    strokeWidth: -1
                    fillColor: Theme.volumeShade

                    PathSvg { path: level.outline }
                }
            }
        }
    }

    MouseArea {
        function request(x) {
            root.volumeRequested(root.interpolate(Math.max(1, Math.min(root.width, x)), root.widths, root.percents))
        }

        anchors.fill: parent
        onPressed: mouse => request(mouse.x)
        onPositionChanged: mouse => request(mouse.x)
    }

    KeyTarget {
        stepping: true
        onStepped: direction => root.volumeRequested(SliderKeys.moved(root.level, direction, root.step, 0, 200))
    }

    Accessible.role: Accessible.Slider
    Accessible.name: qsTr("Volume")
}
