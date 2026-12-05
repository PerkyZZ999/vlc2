pragma Singleton
import QtQuick
import vlc2_app

// Settings rows as the Settings window stored them (`SettingsBridge.value`).
QtObject {
    // The row's value, or `fallback` while it was never changed. Bindings that
    // call it are evaluated again on every settings change.
    function value(key, fallback) {
        return SettingsBridge.revision >= 0 ? once(key, fallback) : fallback
    }

    // The same without the dependency, for values read once.
    function once(key, fallback) {
        const text = SettingsBridge.value(key)
        return text === "" ? fallback : JSON.parse(text)
    }
}
