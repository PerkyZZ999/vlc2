import QtQuick
import Vlc2.Ui

// Text placed and rasterised the way Figma does it, so `x`/`y` can be copied
// from Figma. Figma snaps the baseline to a whole pixel and sizes the box to
// whole pixels (Inter 12: 19x15 for "ON"); Qt keeps both fractional. Glyphs are
// drawn at 4x and box-filtered down because Qt's GPU text anti-aliasing comes
// out ~14 % heavier than Figma's coverage.
Text {
    id: root

    readonly property int supersampling: 4

    font.family: Theme.fontFamily
    renderType: Theme.textRenderType
    topPadding: Math.round(metrics.ascent) - metrics.ascent
    width: Math.ceil(implicitWidth)
    height: Math.ceil(implicitHeight)

    layer.enabled: true
    layer.smooth: true
    layer.mipmap: true
    layer.textureSize: Qt.size(width * supersampling, height * supersampling)

    FontMetrics {
        id: metrics
        font: root.font
    }
}
