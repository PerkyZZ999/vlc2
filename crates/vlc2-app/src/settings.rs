use qtbridge::qobject;
use std::path::PathBuf;
use vlc2_settings::{Settings, Value};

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
        self.settings().values.remove(&key);
        self.notify();
    }

    /// Drops every stored row value: the settings pages show their defaults again.
    #[qslot]
    fn reset_values(&mut self) {
        self.settings().values.clear();
        self.notify();
    }

    #[qslot]
    fn reset_shortcuts(&mut self) {
        self.settings().shortcuts = Default::default();
        self.notify();
    }

    /// The folder of the settings file, as a `file://` URL.
    #[qslot]
    fn config_folder(&self) -> String {
        Settings::default_path()
            .and_then(|path| path.parent().map(|folder| format!("file://{}", folder.display())))
            .unwrap_or_default()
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

/// An HRTF file for "Spatial audio" on headphones (D-051), by extension: `sofa`
/// for `sofalizer`, `wav` (a multichannel HRIR) for `headphone`. The first in
/// `vlc2/hrtf` under the data folder, else libmysofa's shared folder for SOFA.
/// Whether the library can use it is vlc2-core's choice at runtime.
pub fn hrtf_file(extension: &str) -> Option<PathBuf> {
    let user = directories::ProjectDirs::from("org", "vlc2", "vlc2").map(|dirs| dirs.data_dir().join("hrtf"));
    let shared = (extension == "sofa").then(|| PathBuf::from("/usr/share/libmysofa"));
    files_in(user.into_iter().chain(shared), extension)
}

/// The first file with `extension`, by name, in the first folder that has one.
fn files_in(folders: impl IntoIterator<Item = PathBuf>, extension: &str) -> Option<PathBuf> {
    folders.into_iter().find_map(|folder| {
        let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
            .ok()?
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case(extension)))
            .collect();
        files.sort();
        files.into_iter().next()
    })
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
}

#[cfg(test)]
mod sofa_tests {
    use super::files_in;

    #[test]
    fn the_first_sofa_file_of_the_first_folder_that_has_one_wins() {
        let dir = tempfile::tempdir().unwrap();
        let (empty, user, system) = (dir.path().join("empty"), dir.path().join("user"), dir.path().join("system"));
        for folder in [&empty, &user, &system] {
            std::fs::create_dir_all(folder).unwrap();
        }
        std::fs::write(user.join("b.SOFA"), "").unwrap();
        std::fs::write(user.join("a.sofa"), "").unwrap();
        std::fs::write(user.join("c.wav"), "").unwrap();
        std::fs::write(system.join("default.sofa"), "").unwrap();
        assert_eq!(files_in([empty.clone(), user.clone(), system.clone()], "sofa"), Some(user.join("a.sofa")));
        assert_eq!(files_in([empty.clone(), system.clone()], "sofa"), Some(system.join("default.sofa")));
        assert_eq!(files_in([empty, dir.path().join("missing")], "sofa"), None);
    }
}
