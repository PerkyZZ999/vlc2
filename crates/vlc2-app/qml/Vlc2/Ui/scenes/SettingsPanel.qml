import QtQuick
import Vlc2.Ui
import vlc2_app

// Figma "Controls", variants video / audio / subtitle settings (498:2937,
// 536:1059, 763:1958); the variant is the panel's kind.
SettingsPanel {
    kind: AppContext.sceneVariant() || "video"
}
