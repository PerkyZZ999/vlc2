import QtQuick
import QtTest
import "../../crates/vlc2-app/qml/Vlc2/Ui/player/SubTimeline.js" as SubTimeline

TestCase {
    name: "SubTimeline"

    function test_zoom_halves_and_doubles_up_to_the_whole_file() {
        compare(SubTimeline.zoomed(60, 1, 1540), 30)
        compare(SubTimeline.zoomed(15, 1, 1540), 10)
        compare(SubTimeline.zoomed(60, -1, 1540), 120)
        compare(SubTimeline.zoomed(960, -1, 1540), 1540)
        compare(SubTimeline.zoomed(60, -1, 90), 90)
        compare(SubTimeline.zoomed(1540, 1, 1540), 770)
    }

    function test_the_window_follows_the_position_by_pages() {
        compare(SubTimeline.followed(110, 50, 135, 1540), 110)
        compare(SubTimeline.followed(110, 50, 160, 1540), 135)
        compare(SubTimeline.followed(110, 50, 20, 1540), 0)
        compare(SubTimeline.followed(0, 60, 1530, 1540), 1480)
        compare(SubTimeline.followed(0, 1540, 700, 1540), 0)
    }

    function test_pans_by_half_a_window_inside_the_file() {
        compare(SubTimeline.panned(110, 50, 1, 1540), 135)
        compare(SubTimeline.panned(110, 50, -1, 1540), 85)
        compare(SubTimeline.panned(10, 50, -1, 1540), 0)
        compare(SubTimeline.panned(1480, 60, 1, 1540), 1480)
    }

    function test_only_cues_reaching_into_the_window_are_shown() {
        const cues = [100, 104, 108, 111, 130, 133, 160, 162, 165, 170]
        compare(SubTimeline.shown(cues, 110, 50), [108, 111, 130, 133])
        compare(SubTimeline.shown(cues, 0, 100), [])
    }
}
