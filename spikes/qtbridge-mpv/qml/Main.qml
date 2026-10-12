import QtQuick
import QtQuick.Controls
import Vlc2.Video
import vlc2_spike

ApplicationWindow {
    id: root
    readonly property string startFile: Player.startFile()
    width: 960; height: 540; visible: true
    color: "#090909"
    title: "VLC2 spike"

    MpvVideoItem {
        id: video
        anchors.fill: parent
        mpvHandle: Player.handle()
        onReady: if (root.startFile) Player.open(root.startFile)
    }
    Timer { interval: 3000; running: true; onTriggered: root.contentItem.grabToImage(r => r.saveToFile("/tmp/claude-0/grab.png")) }
    Timer { interval: 250; running: true; repeat: true; onTriggered: Player.poll() }
    Label {
        anchors { left: parent.left; bottom: parent.bottom; margins: 12 }
        color: "#D37918"
        text: Player.position.toFixed(1) + " / " + Player.duration.toFixed(1)
    }
}
