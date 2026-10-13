import QtQuick
import Vlc2.Ui
import vlc2_app

// Figma "Onboarding": `--scene Onboarding@welcome`, `@shortcuts`, or `@theme-N`
// for the theme page with accent preset N (0 = orange, frames 1902:3670 …).
Onboarding {
    readonly property string variant: AppContext.sceneVariant()

    page: variant === "welcome" ? 0 : variant === "shortcuts" ? 2 : 1
    Component.onCompleted: if (page === 1) Theme.accent = Number(variant.split("-")[1])

    PlayerScreen {
        topBar.title: ""
        topBar.compact: true
        topBar.menuVisible: false
        controls.position: 130
        controls.duration: 1540
        controls.volume: 50
        controls.seekBar.value: 90 / 1226
    }
}
