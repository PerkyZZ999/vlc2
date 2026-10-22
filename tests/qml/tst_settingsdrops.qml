import QtQuick
import QtTest
import "../../crates/vlc2-app/qml/Vlc2/Ui/settings/SettingsHelp.js" as SettingsHelp
import "../../crates/vlc2-app/qml/Vlc2/Ui/settings/SettingsData.js" as SettingsData

// The rows that cannot work stay, dimmed, with a tip saying why (D-037).
TestCase {
    name: "SettingsDrops"

    readonly property var drops: [
        "general/startup/check-for-updates-automatically", "general/diagnostics/developer-mode",
        "interface/skin/use-a-custom-skin", "interface/skin/skin-file", "interface/window/keep-window-above-other-windows",
        "interface/window/show-window-decorations", "interface/window/play-video-inside-main-window",
        "playback/tracks/preferred-menu-language", "video/output/play-video-as-desktop-wallpaper",
        "audio/visualization/detect-dolby-surround", "subtitles/on-screen-messages/shadow-angle",
        "subtitles/on-screen-messages/text-direction", "subtitles/on-screen-messages/monospace-font",
        "network/security/cipher-preference", "performance/developer/decoder",
        "performance/developer/clock-jitter", "performance/developer/clock-reference-averaging",
    ]

    function test_each_drop_says_why() {
        for (const key of drops) {
            verify(SettingsHelp.isDropped(key), key)
            const tip = SettingsHelp.of(key)
            verify(tip.includes(" Not available: ") && !tip.includes("Not available yet"), key + ": " + tip)
        }
    }

    function test_rows_stay_and_have_a_tip_icon() {
        const rows = {}
        for (const page of Object.values(SettingsData.frames))
            for (const item of page.items)
                if (item.key) rows[item.key] = item
        for (const key of drops) {
            verify(rows[key] !== undefined, key + " is still a row")
            verify(rows[key].infoX !== undefined, key + " shows the info icon for its tip")
        }
    }

    function test_working_rows_are_not_dropped() {
        verify(!SettingsHelp.isDropped("general/diagnostics/log-format"))
    }

    function test_working_rows_do_not_say_not_available() {
        for (const key of ["general/diagnostics/show-minor-warnings", "general/diagnostics/log-format",
                           "interface/playback-controls/start-in-compact-mode", "library/metadata-artwork/use-the-media-library"])
            verify(!SettingsHelp.of(key).includes("Not available"), key + ": " + SettingsHelp.of(key))
    }
}
