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

    function test_delays_move_by_the_step_and_stay_within_ten_seconds() {
        compare(Steps.delaySeconds(Steps.delayPosition(0.5, 0.05)), 0.05)
        compare(Steps.delaySeconds(Steps.delayPosition(Steps.delayPosition(0.5, -0.05), -0.05)), -0.1)
        compare(Steps.delayPosition(1, 0.05), 1)
        compare(Steps.delayPosition(0, -0.05), 0)
    }

    function test_speed_steps_by_a_tenth_within_the_panel() {
        compare(Steps.stepSpeed(1, 1), 1.1)
        compare(Steps.stepSpeed(1, -1), 0.9)
        compare(Steps.stepSpeed(1.95, 1), 2)
        compare(Steps.stepSpeed(0.3, -1), 0.25)
    }
}
