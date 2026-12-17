import QtQuick
import QtTest
import "../../crates/vlc2-app/qml/Vlc2/Ui/player/Steps.js" as Steps

TestCase {
    name: "Steps"

    function test_options_cycle_and_start_over() {
        compare(Steps.nextOption(["Default", "16:9", "4:3"], "Default"), "16:9")
        compare(Steps.nextOption(["Default", "16:9", "4:3"], "4:3"), "Default")
        compare(Steps.nextOption(["Default", "16:9", "4:3"], "unknown"), "Default")
    }
}
