import QtQuick
import QtQuick.Effects
import Vlc2.Ui

// Figma effects "bg blur" and "bg blur + shadow": the part of `source` that
// lies under this item, blurred and cut to the item's rounded shape, with an
// optional drop shadow. Goes under a translucent panel.
Item {
    id: root

    property Item source
    // This item's top-left corner in `source` coordinates.
    property point origin
    property real radius: 0
    property bool shadow: false

    RectangularShadow {
        anchors.fill: parent
        visible: root.shadow
        radius: root.radius
        blur: Theme.shadowRadius
        offset.y: Theme.shadowOffsetY
        color: Theme.shadowColor
    }

    ShaderEffectSource {
        id: under

        sourceItem: root.source
        sourceRect: Qt.rect(root.origin.x, root.origin.y, root.width, root.height)
        // Sized with the backdrop: one created at 0x0 (a popup's) would stay empty.
        anchors.fill: parent
        visible: false
    }

    RoundRect {
        id: shape

        anchors.fill: parent
        radius: root.radius
        color: "black"
        visible: false
        layer.enabled: true
    }

    MultiEffect {
        anchors.fill: parent
        source: under
        blurEnabled: true
        blur: 1
        blurMax: Theme.blurRadius
        maskEnabled: true
        maskSource: shape
    }
}
