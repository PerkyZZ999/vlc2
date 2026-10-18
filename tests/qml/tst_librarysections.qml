import QtQuick
import QtTest
import "../../crates/vlc2-app/qml/Vlc2/Ui/library/LibrarySections.js" as LibrarySections

TestCase {
    name: "LibrarySections"

    readonly property var rows: [
        { section: "home" },
        { section: "videos" },
        { section: "" },
    ]

    function sections(home) {
        return LibrarySections.visible(rows, home).map(row => row.section)
    }

    function test_home_stays_while_the_library_is_on() {
        compare(sections(true), ["home", "videos", ""])
    }

    function test_home_hides_when_the_library_is_off() {
        compare(sections(false), ["videos", ""])
    }

    function test_the_loose_root_is_called_files() {
        compare(LibrarySections.title("vlc2:files"), "Files")
        compare(LibrarySections.title("/films/Shows"), "Shows")
    }
}
