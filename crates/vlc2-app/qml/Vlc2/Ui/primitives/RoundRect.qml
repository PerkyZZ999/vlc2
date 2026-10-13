import QtQuick
import QtQuick.Shapes

// Rounded rectangle with analytic (curve renderer) anti-aliasing. Its edge
// coverage matches Figma's rasteriser far closer than Rectangle's vertex AA
// (Toggle corners: 6 vs 16 differing pixels), so Figma shapes use this.
Shape {
    id: root

    property color color: "transparent"
    property real radius: 0
    property real topRadius: radius
    property real bottomRadius: radius
    property real borderWidth: 0
    property color borderColor: "transparent"

    preferredRendererType: Shape.CurveRenderer

    ShapePath {
        fillColor: root.color
        strokeWidth: root.borderWidth > 0 ? root.borderWidth : -1
        strokeColor: root.borderColor
        joinStyle: ShapePath.MiterJoin

        PathRectangle {
            // Strokes are centred on the path; inset so the border stays inside like Figma's.
            x: root.borderWidth / 2
            y: root.borderWidth / 2
            width: root.width - root.borderWidth
            height: root.height - root.borderWidth
            topLeftRadius: Math.max(0, root.topRadius - root.borderWidth / 2)
            topRightRadius: topLeftRadius
            bottomLeftRadius: Math.max(0, root.bottomRadius - root.borderWidth / 2)
            bottomRightRadius: bottomLeftRadius
        }
    }
}
