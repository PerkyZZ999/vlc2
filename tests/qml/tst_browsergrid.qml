import QtQuick
import QtTest
import "../../crates/vlc2-app/qml/Vlc2/Ui/player/BrowserGrid.js" as BrowserGrid

TestCase {
    name: "BrowserGrid"

    function titles(group) {
        return group.items.map(item => item.title)
    }

    function test_rows_without_headings_are_one_group() {
        const grouped = BrowserGrid.groups([
            { kind: "add", title: "Add" },
            { kind: "folder", title: "Shows" },
        ])
        compare(grouped.length, 1)
        compare(grouped[0].title, "")
        compare(titles(grouped[0]), ["Add", "Shows"])
        compare(grouped[0].items[1].index, 1)
    }

    function test_a_heading_starts_a_group() {
        const grouped = BrowserGrid.groups([
            { kind: "heading", title: "Continue Watching" },
            { kind: "video", title: "One" },
            { kind: "heading", title: "Listen Again" },
            { kind: "audio", title: "Two" },
        ])
        compare(grouped.length, 2)
        compare(grouped[0].title, "Continue Watching")
        compare(grouped[0].index, 0)
        compare(titles(grouped[0]), ["One"])
        compare(grouped[0].items[0].index, 1)
        compare(grouped[1].title, "Listen Again")
        compare(titles(grouped[1]), ["Two"])
    }
}
