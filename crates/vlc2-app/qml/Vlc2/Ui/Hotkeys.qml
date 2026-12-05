pragma Singleton
import QtQuick
import vlc2_app

// Key sequences by action name (`vlc2_settings::Shortcuts`). Bindings that
// call `of` are evaluated again when a shortcut is rebound.
QtObject {
    function of(action) {
        return SettingsBridge.revision >= 0 ? SettingsBridge.shortcut(action) : ""
    }

    // The sequence as menus show it: "Ctrl + O".
    function spelled(action) {
        return of(action).split("+").join(" + ")
    }
}
