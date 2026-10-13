import QtQuick
import Vlc2.Ui

// Text placed the way Figma places it. Figma's "auto" line box is the font
// height rounded to whole pixels, with the glyphs centred in it; Qt puts the
// baseline at the top of an unrounded box. The top padding makes up the
// difference (+0.24 px for Inter 12), so `x`/`y` can be copied from Figma.
Text {
    id: root

    font.family: Theme.fontFamily
    renderType: Theme.textRenderType
    topPadding: (Math.round(metrics.height) - metrics.height) / 2

    FontMetrics {
        id: metrics
        font: root.font
    }
}
