import QtQuick
import QtTest
import "../../crates/vlc2-app/qml/Vlc2/Ui/settings/SettingsOptions.js" as SettingsOptions
import "../../crates/vlc2-app/qml/Vlc2/Ui/player/Clock.js" as Clock
import "../../crates/vlc2-app/qml/Vlc2/Ui/library/OpenGuard.js" as OpenGuard

// The UI's pure JavaScript helpers.
TestCase {
    name: "Helpers"

    function test_ratios_keep_only_ratios() {
        compare(SettingsOptions.ratios("21:9, 32:9;2.76:1  wide 4/3"), ["21:9", "32:9", "2.76:1"])
        compare(SettingsOptions.ratios(""), [])
        compare(SettingsOptions.ratios(undefined), [])
    }

    function test_custom_ratios_join_the_list_once() {
        compare(SettingsOptions.withRatios(["None", "16:9"], "16:9, 21:9, 21:9"), ["None", "16:9", "21:9"])
    }

    function test_choices_add_the_custom_ratios() {
        const stored = key => key === "video/snapshots/custom-crop-ratios" ? "21:9" : ""
        const crop = SettingsOptions.choices("video/framing/crop", "[]", [], stored)
        compare(crop[crop.length - 1], "21:9")
        const aspect = SettingsOptions.choices("video/framing/aspect-ratio", "[]", [], stored)
        verify(!aspect.includes("21:9"))
    }

    function test_optical_drive_choices_list_the_drives_after_none() {
        const drives = () => JSON.stringify([{ device: "/dev/sr0", name: "Optical Drive (/dev/sr0)" }])
        compare(SettingsOptions.choices("playback/files-discs/default-optical-drive", "[]", [], () => "", drives),
                ["-", "Optical Drive (/dev/sr0)"])
        compare(SettingsOptions.choices("playback/files-discs/default-optical-drive", "[]", [], () => "", () => "[]"), ["-"])
    }

    function test_clock_format() {
        compare(Clock.format(0), "00:00:00")
        compare(Clock.format(59.9), "00:00:59")
        compare(Clock.format(3725), "01:02:05")
        compare(Clock.format(-4), "00:00:00")
    }

    function test_a_second_open_within_the_interval_is_refused() {
        verify(OpenGuard.allows(400))
        verify(!OpenGuard.allows(400))
        wait(450)
        verify(OpenGuard.allows(400))
    }
}
