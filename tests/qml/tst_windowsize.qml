import QtQuick
import QtTest
import "../../crates/vlc2-app/qml/Vlc2/Ui/views/WindowSize.js" as WindowSize

TestCase {
    name: "WindowSize"

    function test_compact_opens_at_the_minimum() {
        const size = WindowSize.opened(true, 960, 660)
        compare(size.width, 960)
        compare(size.height, 660)
    }

    function test_otherwise_the_remembered_size_stays() {
        compare(WindowSize.opened(false, 960, 660), null)
    }
}
