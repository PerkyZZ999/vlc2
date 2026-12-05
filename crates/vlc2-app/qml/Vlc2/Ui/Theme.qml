pragma Singleton
import QtQuick
import vlc2_app

// Figma variables of "VLC Redesign (Community)" (docs/project/DESIGN_INVENTORY.md).
// Figma has one light frame (2425:13624); light values it does not show are
// derived from its greys (D-016, docs/design/STATES.md).
QtObject {
    id: theme

    property bool dark: true
    // Index into `accents`, the presets of General settings (Figma 3046:9873).
    property int accent: 0
    readonly property list<string> accents: ["#D37918", "#E15032", "#C49E23", "#19A234", "#18AAD3", "#185DD3", "#8E42FF", "#F052B3", "#AFAFAF"]

    // Companions of the presets other than orange. The onboarding frames
    // (1902:4020 …) fill the played part of the seek bar with the accent at
    // 24 % (blue: 30 %) over the track; the dim tone has no Figma value and
    // keeps orange's proportion (W-006).
    function shade(factor) {
        const c = Qt.color(accents[accent])
        return Qt.rgba(c.r * factor, c.g * factor, c.b * factor, 1)
    }
    function tint() {
        const c = Qt.color(accents[accent]), under = bgB2, a = accent === 5 ? 0.3 : 0.24
        return Qt.rgba(c.r * a + under.r * (1 - a), c.g * a + under.g * (1 - a), c.b * a + under.b * (1 - a), 1)
    }

    readonly property color accentMain: accent > 0 ? accents[accent] : dark ? "#D37918" : "#E8851A"
    // The play button keeps the dark theme's orange in the light frame (2425:13624).
    readonly property color accentButton: accent > 0 ? accentMain : "#D37918"
    readonly property color accentDim: accent > 0 ? shade(0.81) : "#AB6314"
    readonly property color accentLogo: dark ? "#D37918" : "#C2711A"

    readonly property color bgA1: dark ? "#222222" : "#C8C8C8"
    // Light: Figma only shows the bars as 75 % #D5D5D5 over the dark frame (2425:13624); this is that blend.
    readonly property color bgA3: dark ? "#1B1B1B" : "#ABABAB"
    readonly property color bgA3Transparent: dark ? "#191919" : "#D5D5D5"
    readonly property color bgA4: dark ? "#191919" : "#D5D5D5"
    readonly property color bgA5: dark ? "#151515" : "#CFCFCF"
    readonly property color bgAccentBright: accent > 0 ? tint() : dark ? "#371F06" : "#D8BA9A"
    readonly property color bgB1Transparent: dark ? "#0E0E0E" : "#E7E7E7"
    readonly property color bgB2: dark ? "#090909" : "#DEDEDE"
    // Subtitle marks on the seek bar's subtitle timeline (3744:12361): white at 14 %; black at 14 % in light.
    readonly property color cueMark: dark ? "#24FFFFFF" : "#24000000"

    readonly property color dividerBright: dark ? "#373737" : "#9B9B9B"
    readonly property color dividerDim: dark ? "#222222" : "#ACACAC"

    readonly property color fg1: dark ? "#EAEAEA" : "#161616"
    readonly property color fg2: dark ? "#C6C6C6" : "#2E2E2E"
    readonly property color fgA1: dark ? "#969696" : "#404040"
    readonly property color fgA2: dark ? "#8F8F8F" : "#2E2E2E"
    readonly property color fgA3: "#6B6B6B"
    readonly property color fgA4: dark ? "#404040" : "#969696"
    readonly property color fgB1: "#161616"
    // Back of the small "add" marks; Figma fills them with FG-B1, which has no light value.
    readonly property color markBack: dark ? fgB1 : "#C8C8C8"

    // Volume meter gradient (component "volume" 244:184), under a 20 % black shade (none in the light frame).
    readonly property color volumeLow: "#95D318"
    readonly property color volumeMid: "#B2A918"
    readonly property color volumeHigh: "#D37918"
    readonly property color volumeOver: "#FF3737"
    readonly property color volumeShade: dark ? "#33000000" : "transparent"
    readonly property color volumeTrack: dark ? bgB2 : "#888888"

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
    readonly property color thumbnailBack: dark ? "#171717" : "#CFCFCF"
    readonly property color thumbnailShade: "#33000000"
    readonly property color rowThumbnailBack: dark ? "#303030" : "#BEBEBE"
    readonly property color playingShade: "#B3000000"
    readonly property color playingTint: "#33958069"
    readonly property color folderBack: dark ? "#1E1E1E" : "#D2D2D2"
    // Border of the file drop box in the "new playlist" dialog.
    readonly property color wellBorder: dark ? "#2D2D2D" : "#BDBDBD"
    // Theme swatches of the onboarding (1902:3670): the light and dark sample fills.
    readonly property color swatchLight: "#AFAFAF"
    readonly property color swatchDark: "#222222"
    // Hard shadow under the key caps of the onboarding (#5C5C5C at 25 %).
    readonly property color keyShadow: "#405C5C5C"
    // Shadow under an open dropdown (#000000 at 35 %).
    readonly property color dropdownShadow: dark ? "#59000000" : "#33000000"
    // Bars floating over the picture: 95 % in the dark frames, 75 % in the light one (2425:13624).
    readonly property color barOverlay: dark ? overlay(bgA3Transparent) : "#BFD5D5D5"
    // The library beside the player (848:1996): the section icons and the browser behind its list.
    readonly property color browserNavBack: dark ? "#191919" : "#BFD5D5D5"
    readonly property color browserBack: dark ? overlay(bgB1Transparent) : "#CCE7E7E7"
    // Its rows and crumbs keep these greys in both themes (2425:13624 uses them as they are).
    readonly property color rowUnwatched: "#969696"
    readonly property color rowWatched: "#6B6B6B"
    readonly property color crumbDim: "#8F8F8F"
    readonly property color browserDivider: "#222222"
    // Tick marks of the settings sliders.
    readonly property color sliderTick: dark ? "#1A1611" : "#BFB3A6"
    // Hovered or checked row of a menu (Figma `option` 2107:5935).
    readonly property color optionBack: dark ? "#1F1F1F" : "#CDCDCD"

    // Mini-player: its shadow and the shade over the picture while hovered.
    readonly property color miniPlayerShadow: dark ? "#61000000" : "#33000000"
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

    // Derived interaction states (D-012, D-030, docs/design/STATES.md): a hovered
    // control steps up from its surface, a pressed one a step further.
    readonly property color hoverBack: bgA1
    readonly property color pressBack: dark ? "#2C2C2C" : "#BCBCBC"
    // Veil over a hovered picture (library cards).
    readonly property color pictureHover: dark ? "#14FFFFFF" : "#0F000000"
    // Hovered icons move this far toward the strongest text colour.
    function lift(color) {
        return Qt.tint(color, Qt.alpha(fg1, 0.4))
    }

    // Motion (D-012, D-030): durations follow the desktop's animation speed (0 = off).
    readonly property real motionScale: AppContext.animationScale()
    readonly property int motionFast: 120 * motionScale
    readonly property int motionNormal: 200 * motionScale
    readonly property real pressScale: 0.92
    readonly property int tipDelay: 500
}
