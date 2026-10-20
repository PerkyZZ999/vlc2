import QtQuick
import QtTest
import "../../crates/vlc2-app/qml/Vlc2/Ui/settings/SettingsOptions.js" as SettingsOptions

// Rows whose default differs from the value Figma draws.
TestCase {
    name: "SettingsDefaults"

    function test_pause_for_other_apps_starts_off() {
        // Figma draws the switch on; D-041 keeps it off.
        compare(SettingsOptions.initial("playback/startup/pause-when-another-app-uses-audio", true), false)
        compare(SettingsOptions.initial("playback/seeking/show-thumbnail-while-scrubbing", true), true)
        compare(SettingsOptions.initial("interface/window/anything", "drawn"), "drawn")
    }
}
