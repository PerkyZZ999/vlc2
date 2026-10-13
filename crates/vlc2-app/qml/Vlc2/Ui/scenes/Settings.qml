import QtQuick
import Vlc2.Ui
import vlc2_app
import "../settings/SettingsData.js" as SettingsData

// A Figma "Settings - …" frame, chosen with `--scene Settings@<frame id>`, in
// the state Figma shows it: advanced rows open or closed, and scrolled.
SettingsWindow {
    readonly property var shown: SettingsData.frames[AppContext.sceneVariant()]

    category: shown.category
    frame: AppContext.sceneVariant()
    page.advanced: shown.items.some(item => item.type === "advanced" && item.expanded)
    page.contentY: shown.scroll
}
