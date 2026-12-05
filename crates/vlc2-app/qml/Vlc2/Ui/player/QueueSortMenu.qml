import QtQuick
import Vlc2.Ui
import "QueueSort.js" as QueueSort

// Shared by the player queue and the mini-player queue.
OptionMenu {
    id: root

    property var entries: []

    signal moveRequested(int from, int to)

    readonly property list<string> labels: [qsTr("Title A-Z"), qsTr("Title Z-A"), qsTr("Shortest First"), qsTr("By Folder")]

    options: labels.map(label => ({ label }))
    onChosen: index => {
        const current = entries.map(entry => entry.path)
        const wanted = QueueSort.sorted(entries, QueueSort.orders[index]).map(entry => entry.path)
        QueueSort.moves(current, wanted).forEach(([from, to]) => root.moveRequested(from, to))
    }
}
