pragma Singleton
import QtQuick
import vlc2_app

// Figma variables of "VLC Redesign (Community)" (docs/project/DESIGN_INVENTORY.md).
// Light values the Figma frames do not define yet fall back to the dark value
// and are tracked in W-006.
QtObject {
    id: theme

    property bool dark: true
    // Index into `accents`, the presets of General settings (Figma 3046:9873).
    property int accent: 0
    readonly property var accents: ["#D37918", "#E15032", "#C49E23", "#19A234", "#18AAD3", "#185DD3", "#8E42FF", "#F052B3", "#AFAFAF"]

    // Companions of the presets other than orange. The onboarding frames
    // (1902:4020 …) fill the played part of the seek bar with the accent at
    // 24 % (blue: 30 %) over the track; the dim tone has no Figma value and
    // keeps orange's proportion (W-006).
    function shade(factor) {
        const c = Qt.color(accents[accent])
        return Qt.rgba(c.r * factor, c.g * factor, c.b * factor, 1)
    }
    function tint() {
        const c = Qt.color(accents[accent]), under = Qt.color("#090909"), a = accent === 5 ? 0.3 : 0.24
        return Qt.rgba(c.r * a + under.r * (1 - a), c.g * a + under.g * (1 - a), c.b * a + under.b * (1 - a), 1)
    }

    readonly property color accentMain: accent > 0 ? accents[accent] : dark ? "#D37918" : "#E8851A"
    // The play button keeps the dark theme's orange in the light frame (2425:13624).
    readonly property color accentButton: accent > 0 ? accentMain : "#D37918"
    readonly property color accentDim: accent > 0 ? shade(0.81) : "#AB6314"
    readonly property color accentLogo: dark ? "#D37918" : "#C2711A"

    readonly property color bgA1: "#222222"
    // Light: Figma only shows the bars as 75 % #D5D5D5 over the dark frame (2425:13624); this is that blend.
    readonly property color bgA3: dark ? "#1B1B1B" : "#ABABAB"
    readonly property color bgA3Transparent: dark ? "#191919" : "#D5D5D5"
    readonly property color bgA4: "#191919"
    readonly property color bgA5: dark ? "#151515" : "#888888"
    readonly property color bgAccentBright: accent > 0 && dark ? tint() : dark ? "#371F06" : "#D8BA9A"
    readonly property color bgB1Transparent: dark ? "#0E0E0E" : "#E7E7E7"
    readonly property color bgB2: dark ? "#090909" : "#DEDEDE"

    readonly property color dividerBright: dark ? "#373737" : "#9B9B9B"
    readonly property color dividerDim: dark ? "#222222" : "#ACACAC"

    readonly property color fg1: "#EAEAEA"
    readonly property color fg2: "#C6C6C6"
    readonly property color fgA1: "#969696"
    readonly property color fgA2: dark ? "#8F8F8F" : "#2E2E2E"
    readonly property color fgA3: "#6B6B6B"
    readonly property color fgA4: "#404040"
    readonly property color fgB1: "#161616"

    // Volume meter gradient (component "volume" 244:184), under a 20 % black shade.
    readonly property color volumeLow: "#95D318"
    readonly property color volumeMid: "#B2A918"
    readonly property color volumeHigh: "#D37918"
    readonly property color volumeOver: "#FF3737"
    readonly property color volumeShade: "#33000000"
    readonly property color volumeTrack: dark ? bgB2 : bgA5

    // Grey of the same luminosity: Figma's "Luminosity" blend over the neutral
    // dark surfaces, used for disabled accent controls.
    function luminosity(color) {
        const y = 0.3 * color.r + 0.59 * color.g + 0.11 * color.b
        return Qt.rgba(y, y, y, color.a)
    }

    // Floating panels are 95 % opaque over a blurred backdrop.
    function overlay(color) {
        return Qt.alpha(color, 0.95)
    }

    // Media thumbnails: backing colour and the 20 % shade Figma lays over the picture.
    readonly property color thumbnailBack: "#171717"
    readonly property color thumbnailShade: "#33000000"
    readonly property color rowThumbnailBack: "#303030"
    readonly property color playingShade: "#B3000000"
    readonly property color playingTint: "#33958069"
    readonly property color folderBack: "#1E1E1E"
    // Border of the file drop box in the "new playlist" dialog.
    readonly property color wellBorder: "#2D2D2D"
    // Hard shadow under the key caps of the onboarding (#5C5C5C at 25 %).
    readonly property color keyShadow: "#405C5C5C"
    // Shadow under an open dropdown (#000000 at 35 %).
    readonly property color dropdownShadow: "#59000000"
    // Tick marks of the settings sliders.
    readonly property color sliderTick: "#1A1611"
    // Hovered or checked row of a menu (Figma `option` 2107:5935).
    readonly property color optionBack: "#1F1F1F"

    // Mini-player: its shadow and the shade over the picture while hovered.
    readonly property color miniPlayerShadow: "#61000000"
    readonly property color miniPlayerShade: "#99000000"

    // Glow around the cover art in music mode.
    readonly property color coverGlow: "#08FFFFFF"

    // Effects "bg blur" / "bg blur + shadow".
    readonly property int blurRadius: 50
    readonly property color shadowColor: "#75000000"
    readonly property int shadowOffsetY: 8
    readonly property int shadowRadius: 15

    // Typography: Inter 3.19 (SIL OFL 1.1), which the Figma renders match, bundled
    // under the family name "Vlc2 Inter" so a system Inter 4 cannot replace it (D-014).
    readonly property FontLoader interLight: FontLoader { source: AppContext.fontUrl("Inter-Light.ttf") }
    readonly property FontLoader interRegular: FontLoader { source: AppContext.fontUrl("Inter-Regular.ttf") }
    readonly property FontLoader interMedium: FontLoader { source: AppContext.fontUrl("Inter-Medium.ttf") }
    readonly property FontLoader interSemiBold: FontLoader { source: AppContext.fontUrl("Inter-SemiBold.ttf") }
    readonly property FontLoader interBold: FontLoader { source: AppContext.fontUrl("Inter-Bold.ttf") }
    readonly property FontLoader dmMono: FontLoader { source: AppContext.fontUrl("DMMono-Regular.ttf") }
    readonly property string fontFamily: interRegular.name
    // Key names in the Keyboard Shortcuts dialog.
    readonly property string monoFamily: dmMono.name
    // Curve rendering tracks Figma's unhinted, fractional-baseline text best
    // (Toggle: ~45 % fewer differing pixels than the default).
    readonly property int textRenderType: Text.CurveRendering

    // Motion (D-012, docs/design/STATES.md).
    readonly property int motionFast: 120
    readonly property int motionNormal: 200
}
