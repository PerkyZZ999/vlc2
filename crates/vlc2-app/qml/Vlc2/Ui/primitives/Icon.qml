import QtQuick
import QtQuick.Shapes
import Vlc2.Ui
import "../icons/IconData.js" as IconData

// A variant of the Figma "Icon" component set (42:356), by generated name
// (tools/figma-icons.py), drawn from Figma's own outlines in a 24x24 box.
Item {
    id: root

    required property string name
    readonly property var icon: IconData.icons[name] ?? { c: "fgA2", p: [] }
    // Main colour as drawn in Figma; secondary colours of two-tone icons stay on their tokens.
    readonly property color figmaColor: Theme[icon.c]
    property color color: figmaColor

    implicitWidth: 24
    implicitHeight: 24

    // Drawn at 4x and box-filtered down: thin strokes get Figma's exact pixel
    // coverage, which the shape renderer's own anti-aliasing does not give.
    layer.enabled: true
    layer.smooth: true
    layer.mipmap: true
    layer.textureSize: Qt.size(width * 4, height * 4)

    Repeater {
        model: root.icon.p

        Shape {
            id: shape

            required property var modelData

            // The outlines are in a 24 px box; other sizes scale them.
            scale: root.width / 24
            transformOrigin: Item.TopLeft
            preferredRendererType: Shape.CurveRenderer

            ShapePath {
                strokeWidth: -1
                fillColor: shape.modelData.c ? Theme[shape.modelData.c] : root.color
                fillRule: ShapePath.OddEvenFill

                PathSvg { path: shape.modelData.d }
            }
        }
    }
}
