mod equalizer;
mod presets;
use std::collections::BTreeMap;

use presets::Presets;
use qtbridge::qobject;
use vlc2_settings::{Settings, Value};

#[derive(Default, serde::Deserialize)]
#[serde(transparent)]
pub(crate) struct Rows(BTreeMap<String, Value>);

impl Rows {
    pub(crate) fn has(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }
    pub(crate) fn on(&self, key: &str, fallback: bool) -> bool {
        match self.0.get(key) {
            Some(Value::Bool(value)) => *value,
            _ => fallback,
        }
    }
    pub(crate) fn number(&self, key: &str) -> Option<f64> {
        match self.0.get(key) {
            Some(Value::Number(n)) => Some(*n),
            Some(Value::Text(text)) => text.trim().parse().ok().filter(|n: &f64| n.is_finite()),
            _ => None,
        }
    }
    pub(crate) fn choice(&self, key: &str) -> Option<&str> {
        match self.0.get(key) {
            Some(Value::Text(text)) => Some(text),
            _ => None,
        }
    }
    pub(crate) fn text<'a>(&'a self, key: &str, fallback: &'a str) -> &'a str {
        self.choice(key).unwrap_or(fallback)
    }
}

/// The Settings window's store, exposed to QML as the `SettingsBridge`
/// singleton: one value per row key, written to the settings file on change.
#[derive(Default)]
pub struct SettingsBridge {
    settings: Option<Settings>,
    /// Bumped on every change, so QML bindings read the values again.
    revision: i64,
}

#[qobject(Singleton, ConvertToCamelCase)]
impl SettingsBridge {
    qproperty!("revision", Member = revision, Notify = changed);

    /// Send only playback and library rows. Preset books can contain many copies of these values.
    #[qslot]
    fn playback_settings(&mut self) -> String {
        let rows: BTreeMap<_, _> = self
            .settings()
            .values
            .iter()
            .filter(|(key, _)| {
                matches!(
                    key.split('/').next(),
                    Some(
                        "audio"
                            | "video"
                            | "playback"
                            | "subtitles"
                            | "performance"
                            | "network"
                            | "library"
                            | "privacy"
                    )
                ) || key.starts_with("general/diagnostics/")
                    || key.starts_with("player/playback/")
            })
            .collect();
        serde_json::to_string(&rows).expect("settings contain only scalar values")
    }

    /// A panel slider can enable its effect. Save both rows together, including on drag.
    #[qslot]
    fn set_panel_level(&mut self, key: String, level: f64) {
        if !level.is_finite() {
            return;
        }
        let values = &mut self.settings().values;
        let (effect, enabled) = match key.as_str() {
            "subtitles/appearance/background-opacity" => {
                let background = "subtitles/appearance/background";
                let mode = match values.get(background) {
                    _ if level == 0. => "None",
                    Some(Value::Text(mode)) if mode != "None" => mode.as_str(),
                    _ => "Translucent",
                };
                (background, Value::Text(mode.into()))
            }
            key if key.starts_with("audio/effects/equalizer/") => ("audio/effects/equalizer", Value::Bool(true)),
            key if key.starts_with("audio/compressor/") => ("audio/effects/compressor", Value::Bool(true)),
            _ => return,
        };
        if values.get(effect) == Some(&enabled) && values.get(&key) == Some(&Value::Number(level)) {
            return;
        }
        values.insert(key, Value::Number(level));
        values.insert(effect.into(), enabled);
        self.notify();
    }

    #[qslot]
    fn select_equalizer(&mut self, name: String, from_panel: bool) {
        if equalizer::select(self.settings(), name, from_panel) {
            self.notify();
        }
    }

    #[qslot]
    fn preset_names(&mut self, kind: String) -> Vec<String> {
        Presets::read(self.settings(), &kind).map(Presets::names).unwrap_or_default()
    }

    #[qslot]
    fn save_preset(&mut self, kind: String, name: String) {
        if let Some(book) = Presets::read(self.settings(), &kind)
            && book.save(self.settings(), name)
        {
            self.notify();
        }
    }

    #[qslot]
    fn apply_preset(&mut self, kind: String, name: String) {
        if let Some(book) = Presets::read(self.settings(), &kind)
            && book.apply(self.settings(), &name)
        {
            self.notify();
        }
    }

    /// Whether the first-run pages were completed (or skipped with `--no-onboarding`).
    #[qslot]
    fn onboarding_done(&mut self) -> bool {
        crate::args::get().no_onboarding || self.settings().onboarding_done
    }

    #[qslot]
    fn finish_onboarding(&mut self) {
        self.settings().onboarding_done = true;
        self.save();
    }

    /// Key sequence of a `vlc2_settings::Shortcuts` action; empty if unknown.
    #[qslot]
    fn shortcut(&mut self, action: String) -> String {
        self.settings().shortcuts.get(&action).unwrap_or_default().to_owned()
    }

    /// Rebinds an action and saves; QML shortcuts follow through `revision`.
    #[qslot]
    fn set_shortcut(&mut self, action: String, keys: String) {
        if self.settings().shortcuts.get(&action) == Some(keys.as_str()) {
            return;
        }
        if self.settings().shortcuts.set(&action, &keys) {
            self.notify();
        }
    }

    /// The folder the first-run page proposes: the user's videos directory.
    #[qslot]
    fn default_media_folder(&self) -> String {
        directories::UserDirs::new().map(|dirs| media_folder(dirs.video_dir(), dirs.home_dir())).unwrap_or_default()
    }

    /// Where snapshots go unless the settings name a folder: the pictures directory, or home without one.
    #[qslot]
    fn pictures_folder(&self) -> String {
        directories::UserDirs::new()
            .map(|dirs| dirs.picture_dir().unwrap_or(dirs.home_dir()).display().to_string())
            .unwrap_or_default()
    }

    /// Name of the current profile.
    #[qslot]
    fn profile(&mut self) -> String {
        self.settings().profile.clone()
    }

    #[qslot]
    fn profile_names(&mut self) -> Vec<String> {
        self.settings().profile_names()
    }

    /// Takes up another profile's values; the settings then act as that profile set them.
    #[qslot]
    fn switch_profile(&mut self, name: String) {
        if self.settings().switch_profile(&name) {
            self.notify();
        }
    }

    /// Makes a profile from the current values and switches to it.
    #[qslot]
    fn new_profile(&mut self, name: String) {
        if self.settings().new_profile(&name) {
            self.notify();
        }
    }

    /// Renames the current profile.
    #[qslot]
    fn rename_profile(&mut self, name: String) {
        if self.settings().rename_profile(&name) {
            self.notify();
        }
    }

    /// Drops the current profile and switches to another. The last profile stays.
    #[qslot]
    fn delete_profile(&mut self) {
        if self.settings().delete_profile() {
            self.notify();
        }
    }

    /// Forgets one stored row.
    #[qslot]
    fn remove_value(&mut self, key: String) {
        if self.settings().values.remove(&key).is_some() {
            self.notify();
        }
    }

    /// Drops every stored row value: the settings pages show their defaults again.
    #[qslot]
    fn reset_values(&mut self) {
        if !self.settings().values.is_empty() {
            self.settings().values.clear();
            self.notify();
        }
    }

    #[qslot]
    fn reset_shortcuts(&mut self) {
        let defaults = Default::default();
        if self.settings().shortcuts != defaults {
            self.settings().shortcuts = defaults;
            self.notify();
        }
    }

    /// The folder of the settings file, as a `file://` URL.
    #[qslot]
    fn config_folder(&self) -> String {
        Settings::default_path().and_then(|path| path.parent().map(crate::paths::file_url)).unwrap_or_default()
    }

    #[qsignal]
    fn changed(&mut self);

    /// The stored value of a row as JSON (`true`, `2`, `"text"`); empty if the row was never changed.
    #[qslot]
    fn value(&mut self, key: String) -> String {
        match self.settings().values.get(&key) {
            Some(Value::Bool(on)) => on.to_string(),
            Some(Value::Number(number)) => number.to_string(),
            Some(Value::Text(text)) => serde_json::Value::from(text.as_str()).to_string(),
            None => String::new(),
        }
    }

    /// Stores a row's value, given as JSON, and saves the settings file.
    #[qslot]
    fn set_value(&mut self, key: String, json: String) {
        let value = match serde_json::from_str(&json) {
            Ok(serde_json::Value::Bool(on)) => Value::Bool(on),
            Ok(serde_json::Value::Number(number)) => Value::Number(number.as_f64().unwrap_or_default()),
            Ok(serde_json::Value::String(text)) => Value::Text(text),
            _ => {
                tracing::warn!("setting {key}: unsupported value {json}");
                return;
            }
        };
        if self.settings().values.get(&key) == Some(&value) {
            return;
        }
        if key == crate::priority::KEY {
            crate::priority::apply(Some(&value));
        }
        self.settings().values.insert(key, value);
        self.notify();
    }

    fn notify(&mut self) {
        self.save();
        self.revision += 1;
        self.changed();
    }

    fn save(&mut self) {
        if let Some(path) = Settings::default_path()
            && let Err(err) = self.settings().save(&path)
        {
            tracing::warn!("cannot save the settings: {err}");
        }
    }

    fn settings(&mut self) -> &mut Settings {
        self.settings.get_or_insert_with(|| crate::settings().clone())
    }
}

/// The videos directory, or home when the desktop names none (D-045).
fn media_folder(videos: Option<&std::path::Path>, home: &std::path::Path) -> String {
    videos.unwrap_or(home).display().to_string()
}

#[cfg(test)]
mod media_folder_tests {
    use super::media_folder;
    use std::path::Path;

    #[test]
    fn the_first_run_folder_is_the_videos_folder() {
        assert_eq!(media_folder(Some(Path::new("/home/me/Videos")), Path::new("/home/me")), "/home/me/Videos");
    }

    #[test]
    fn without_a_videos_folder_it_is_home() {
        assert_eq!(media_folder(None, Path::new("/home/me")), "/home/me");
    }

    #[test]
    fn the_shortcuts_dialog_lists_every_action() {
        let table = include_str!("../qml/Vlc2/Ui/dialogs/ShortcutSections.js");
        for action in vlc2_settings::Shortcuts::ACTIONS {
            assert!(table.contains(&format!("[\"{action}\", ")), "{action} is not in ShortcutSections.js");
        }
    }
}
