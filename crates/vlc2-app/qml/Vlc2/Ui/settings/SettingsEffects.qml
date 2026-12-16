import QtQuick
import Vlc2.Ui
import vlc2_app

QtObject {
    id: root

    // Scene renders must leave the library and player alone.
    property bool active: true

    function stored(key, fallback) {
        return Stored.value(key, fallback)
    }

    Component.onCompleted: if (active) LibraryBridge.applyLibrarySettings(SettingsBridge.playbackSettings())

    function apply() {
        if (!active)
            return
        const snapshot = SettingsBridge.playbackSettings()
        LibraryBridge.applyLibrarySettings(snapshot)
        PlayerBridge.applyPlayback(snapshot, Qt.locale().name, AppContext.fontUrl("Inter-Regular.ttf").replace("file://", ""))
    }

    property Connections changes: Connections {
        target: SettingsBridge
        function onChanged() { root.apply() }
    }
}
