import QtQuick
import Vlc2.Ui

// Text placed and rasterised the way Figma does it, so `x`/`y` can be copied
// from Figma. Figma's line box is the font height rounded to whole pixels, the
// baseline is snapped to a whole pixel inside it, and a box on a fractional
// position is drawn from the whole pixel above/left of it (measured on Player
// 247:445). Glyphs are drawn at 4x and box-filtered down because Qt's GPU text
// anti-aliasing comes out ~14 % heavier than Figma's coverage.
Item {
    id: root

    property alias text: label.text
    property alias textFormat: label.textFormat
    property alias color: label.color
    property alias font: label.font
    property alias elide: label.elide
    property alias horizontalAlignment: label.horizontalAlignment

    // Breaks the text into lines of `lineHeight` to fit the width.
    property bool wrap: false

    // Fixed line box height (Figma "line height"); 0 = the font's own.
    property real lineHeight: 0
    readonly property real lineBox: lineHeight > 0 ? lineHeight : Math.round(metrics.height)
    readonly property int supersampling: 4
    readonly property real baselineY: Math.round(metrics.ascent + (lineBox - metrics.height) / 2)
    // Fractional part of the scene position, removed when drawing.
    // Measured, not derived: Figma's glyphs sit this much above the whole-pixel
    // baseline (sweep over the menu and library references, see VALIDATION.md).
    readonly property real figmaLift: 0.1
    // Also measured: Figma's word spaces are this much wider than Qt's (a
    // 595 px line of the onboarding text ends 1 px short without it).
    readonly property real figmaSpace: 0.05
    property point subpixel: Qt.point(0, 0)

    function updateSubpixel() {
        const p = mapToItem(null, 0, 0)
        const offset = Qt.point(p.x - Math.floor(p.x), p.y - Math.floor(p.y))
        if (offset !== subpixel)
            subpixel = offset
    }

    implicitWidth: Math.ceil(label.implicitWidth)
    implicitHeight: lineBox * (wrap ? label.lineCount : 1)

    // Any ancestor can move this item (layouts, scrolling), so the offset is
    // checked before every frame; it only changes when the position does.
    Connections {
        target: root.Window.window
        function onAfterAnimating() { root.updateSubpixel() }
    }

    Item {
        x: -root.subpixel.x
        y: -root.subpixel.y
        width: root.width
        height: root.height

        layer.enabled: true
        layer.smooth: true
        layer.mipmap: true
        layer.textureSize: Qt.size(width * root.supersampling, height * root.supersampling)

        Text {
            id: label

            y: root.baselineY - metrics.ascent - root.figmaLift
            width: root.width
            wrapMode: root.wrap ? Text.WordWrap : Text.NoWrap
            lineHeightMode: root.wrap ? Text.FixedHeight : Text.ProportionalHeight
            lineHeight: root.wrap ? root.lineBox : 1
            font.family: Theme.fontFamily
            font.hintingPreference: Font.PreferNoHinting
            font.wordSpacing: root.figmaSpace
            renderType: Theme.textRenderType
        }
    }

    FontMetrics {
        id: metrics
        font: label.font
    }
}
