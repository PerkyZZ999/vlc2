import QtQuick
import QtTest
import "../../crates/vlc2-app/qml/Vlc2/Ui/player/SliderKeys.js" as SliderKeys

TestCase {
    name: "SliderKeys"

    function test_steps_and_stays_inside() {
        compare(SliderKeys.moved(0.4, 1, 0.05, 0, 1), 0.45)
        compare(SliderKeys.moved(0.4, -1, 0.05, 0, 1), 0.35)
        compare(SliderKeys.moved(0.98, 1, 0.05, 0, 1), 1)
        compare(SliderKeys.moved(0.02, -1, 0.05, 0, 1), 0)
        compare(SliderKeys.moved(198, 1, 5, 0, 200), 200)
        compare(SliderKeys.moved(3, -1, 5, 0, 200), 0)
        compare(SliderKeys.moved(40, 1, 0, 0, 200), 40)
    }
}
