import QtQuick
import QtTest
import "../../crates/vlc2-app/qml/Vlc2/Ui/player/QueueSort.js" as QueueSort

TestCase {
    name: "QueueSort"

    readonly property var queue: [
        { path: "/b/Ep 10.mkv", title: "Ep 10", duration: 0 },
        { path: "/a/Ep 2.mkv", title: "Ep 2", duration: 300 },
        { path: "/a/ep 1.mkv", title: "ep 1", duration: 120 },
    ]

    function titles(entries) {
        return entries.map(entry => entry.title)
    }

    // Applies the moves to a copy, the way the player does.
    function replay(current, moves) {
        const order = current.slice()
        moves.forEach(([from, to]) => order.splice(to, 0, order.splice(from, 1)[0]))
        return order
    }

    function test_orders() {
        compare(titles(QueueSort.sorted(queue, "title")), ["ep 1", "Ep 2", "Ep 10"])
        compare(titles(QueueSort.sorted(queue, "title-desc")), ["Ep 10", "Ep 2", "ep 1"])
        compare(titles(QueueSort.sorted(queue, "length")), ["ep 1", "Ep 2", "Ep 10"], "unknown lengths last")
        compare(titles(QueueSort.sorted(queue, "folder")), ["ep 1", "Ep 2", "Ep 10"])
    }

    function test_moves_reach_the_wanted_order() {
        const current = queue.map(entry => entry.path)
        for (const order of QueueSort.orders) {
            const wanted = QueueSort.sorted(queue, order).map(entry => entry.path)
            compare(replay(current, QueueSort.moves(current, wanted)), wanted, order)
        }
    }

    function test_duplicates_and_sorted_queues() {
        compare(QueueSort.moves(["a", "b", "c"], ["a", "b", "c"]), [])
        const current = ["x", "y", "x", "z"]
        const wanted = ["x", "x", "y", "z"]
        compare(replay(current, QueueSort.moves(current, wanted)), wanted)
    }

    function test_equal_keys_keep_the_original_order() {
        const entries = [
            { path: "a", title: "Episode 2", duration: 120 },
            { path: "b", title: "episode 2", duration: 120 },
            { path: "c", title: "Episode 1", duration: 0 },
            { path: "d", title: "Episode 3" },
        ]
        const paths = order => QueueSort.sorted(entries, order).map(entry => entry.path)
        compare(paths("title"), ["c", "a", "b", "d"])
        compare(paths("title-desc"), ["d", "a", "b", "c"])
        compare(paths("length"), ["a", "b", "c", "d"])
        compare(entries.map(entry => entry.path), ["a", "b", "c", "d"], "sorting leaves the input intact")
    }
}
