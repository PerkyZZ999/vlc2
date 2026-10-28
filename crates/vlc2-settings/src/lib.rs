//! Typed settings persisted as TOML under the XDG config dir.
//!
//! Sections mirror the Settings window categories from the Figma design.
//! Unknown keys are ignored and missing keys take defaults, so older and
//! newer files both load.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("settings I/O at {path}: {source}")]
    Io { path: PathBuf, source: std::io::Error },
    #[error("settings serialization: {0}")]
    Serialize(#[from] toml::ser::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Current on-disk format version; bump with a migration in [`Settings::load`].
pub const VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub version: u32,
    pub general: General,
    pub playback: Playback,
    pub audio: Audio,
    pub shortcuts: Shortcuts,
    pub onboarding_done: bool,
    /// Name of the profile whose values are in `values`.
    pub profile: String,
    /// What was changed in the Settings window, by row key (`general/appearance/theme`).
    /// Rows that were never touched are absent and show their default.
    pub values: BTreeMap<String, Value>,
    /// The values of every profile but the current one, as they were when it was left.
    pub profiles: BTreeMap<String, BTreeMap<String, Value>>,
}

/// Value of one Settings window row: a switch, a number (slider position,
/// chosen segment) or text (field, dropdown choice, colour).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Bool(bool),
    Number(f64),
    Text(String),
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: VERSION,
            general: General::default(),
            playback: Playback::default(),
            audio: Audio::default(),
            shortcuts: Shortcuts::default(),
            onboarding_done: false,
            profile: "Movies".into(),
            values: BTreeMap::new(),
            // The profiles of Figma's "Profiles" menu (6648:20666).
            profiles: ["Shows", "Music", "Work"].into_iter().map(|name| (name.to_owned(), BTreeMap::new())).collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    pub language: String,
    pub show_dialogs: bool,
    pub check_updates: bool,
    pub save_log: bool,
}

impl Default for General {
    fn default() -> Self {
        Self { language: "en".into(), show_dialogs: false, check_updates: false, save_log: false }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Playback {
    /// mpv `hwdec` value.
    pub hwdec: String,
    pub resume: bool,
}

impl Default for Playback {
    fn default() -> Self {
        Self { hwdec: "auto-safe".into(), resume: true }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Audio {
    /// Volume in percent.
    pub volume: f64,
    pub muted: bool,
}

impl Default for Audio {
    fn default() -> Self {
        Self { volume: 100.0, muted: false }
    }
}

/// Declares the shortcut actions once: the struct, its defaults, `ACTIONS`, `get` and `set`.
macro_rules! shortcuts {
    ($($action:ident: $keys:literal,)*) => {
        /// Key sequences (Qt portable text, e.g. `Ctrl+Right`) per action. Defaults
        /// are those of the Figma onboarding page ("Shortcuts"), then the Figma
        /// "Keyboard Shortcuts" screen where the page is silent; the rest follow VLC 3.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        #[serde(default)]
        pub struct Shortcuts {
            $(pub $action: String,)*
        }

        impl Default for Shortcuts {
            fn default() -> Self {
                Self { $($action: $keys.into(),)* }
            }
        }

        impl Shortcuts {
            /// The actions, named like their fields.
            pub const ACTIONS: &[&str] = &[$(stringify!($action),)*];

            /// Key sequence for an action named like its field (`play_pause`).
            pub fn get(&self, action: &str) -> Option<&str> {
                match action {
                    $(stringify!($action) => Some(&self.$action),)*
                    _ => None,
                }
            }

            /// Binds an action to a key sequence; `false` if there is no such action.
            pub fn set(&mut self, action: &str, keys: &str) -> bool {
                match action {
                    $(stringify!($action) => self.$action = keys.to_owned(),)*
                    _ => return false,
                }
                true
            }
        }
    };
}

shortcuts! {
    toggle_fullscreen: "F",
    exit_fullscreen: "Esc",
    show_time: "T",
    show_controls: "I",
    play_pause: "Space",
    stop: "S",
    next: ">",
    previous: "<",
    next_program: "X",
    seek_forward: "Right",
    seek_backward: "Left",
    volume_up: "Up",
    volume_down: "Down",
    mute: "M",
    open_network: "Ctrl+N",
    open_settings: "Ctrl+P",
    open_file: "Ctrl+O",
    open_folder: "Ctrl+F",
    hide_ui: "Ctrl+\\",
    quit: "Ctrl+Q",
    frame_forward: ".",
    frame_backward: ",",
    cycle_subtitles: "V",
    cycle_audio: "B",
    toggle_queue: "Q",
    toggle_library: "L",
    snapshot: "Shift+S",
    record: "Shift+R",
    jump_very_short_forward: "Shift+Right",
    jump_very_short_backward: "Shift+Left",
    jump_medium_forward: "Ctrl+Right",
    jump_medium_backward: "Ctrl+Left",
    jump_long_forward: "Ctrl+Alt+Right",
    jump_long_backward: "Ctrl+Alt+Left",
    faster: "]",
    slower: "[",
    normal_speed: "=",
    audio_delay_up: "K",
    audio_delay_down: "J",
    subtitle_delay_up: "H",
    subtitle_delay_down: "G",
    cycle_aspect_ratio: "A",
    cycle_crop: "C",
    cycle_zoom: "Z",
    toggle_deinterlace: "D",
    ab_loop: "Shift+L",
    go_to_time: "Ctrl+T",
    media_information: "Ctrl+I",
}

impl Settings {
    /// Every profile by name, the current one included.
    pub fn profile_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.profiles.keys().cloned().collect();
        names.push(self.profile.clone());
        names.sort_by_key(|name| name.to_lowercase());
        names
    }

    /// Keeps the current values under their profile and takes up `name`'s;
    /// `false` for an unknown profile.
    pub fn switch_profile(&mut self, name: &str) -> bool {
        if name == self.profile {
            return true;
        }
        let Some(values) = self.profiles.remove(name) else {
            return false;
        };
        let left = std::mem::replace(&mut self.values, values);
        self.profiles.insert(std::mem::replace(&mut self.profile, name.to_owned()), left);
        true
    }

    /// Makes a profile from the current values and switches to it; `false` if the name is taken or blank.
    pub fn new_profile(&mut self, name: &str) -> bool {
        let name = name.trim();
        if name.is_empty() || self.profile_names().iter().any(|known| known == name) {
            return false;
        }
        self.profiles.insert(self.profile.clone(), self.values.clone());
        self.profile = name.to_owned();
        true
    }

    /// Renames the current profile. `false` when `name` is blank, unchanged, or already used.
    pub fn rename_profile(&mut self, name: &str) -> bool {
        let name = name.trim();
        if name.is_empty() || name == self.profile || self.profile_names().iter().any(|known| known == name) {
            return false;
        }
        self.profile = name.to_owned();
        true
    }

    /// Drops the current profile and switches to another one. `false` when it is the only profile.
    pub fn delete_profile(&mut self) -> bool {
        let Some(other) = self.profile_names().into_iter().find(|name| name != &self.profile) else {
            return false;
        };
        let removed = self.profile.clone();
        if !self.switch_profile(&other) {
            return false;
        }
        self.profiles.remove(&removed);
        true
    }

    /// Forgets one stored row, so the next read is the default again.
    pub fn remove_value(&mut self, key: &str) {
        self.values.remove(key);
    }

    /// `~/.config/vlc2/settings.toml` (or the platform equivalent).
    pub fn default_path() -> Option<PathBuf> {
        directories::ProjectDirs::from("org", "vlc2", "vlc2").map(|d| d.config_dir().join("settings.toml"))
    }

    /// Loads settings; a missing file yields defaults. A file that fails to
    /// parse is kept as `<name>.bak` and defaults are returned.
    pub fn load(path: &Path) -> Result<Self> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(source) => {
                return Err(Error::Io { path: path.into(), source });
            }
        };
        match toml::from_str::<Settings>(&text) {
            Ok(mut settings) => {
                settings.version = VERSION;
                Ok(settings)
            }
            Err(err) => {
                tracing::warn!("invalid settings at {}: {err}; using defaults", path.display());
                let backup = path.with_extension("toml.bak");
                fs::rename(path, &backup).map_err(|source| Error::Io { path: backup, source })?;
                Ok(Self::default())
            }
        }
    }

    /// Writes atomically (temp file + rename).
    pub fn save(&self, path: &Path) -> Result<()> {
        let io = |source| Error::Io { path: path.into(), source };
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(io)?;
        }
        let tmp = path.with_extension("toml.tmp");
        fs::write(&tmp, toml::to_string_pretty(self)?).map_err(io)?;
        fs::rename(&tmp, path).map_err(io)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_gives_defaults() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(Settings::load(&dir.path().join("none.toml")).unwrap(), Settings::default());
    }

    #[test]
    fn round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cfg/settings.toml");
        let mut s = Settings::default();
        s.general.save_log = true;
        s.audio.volume = 55.0;
        s.values.insert("general/theme".into(), Value::Number(1.0));
        s.values.insert("general/save-a-log".into(), Value::Bool(true));
        s.values.insert("subtitles/text-color".into(), Value::Text("#FFFFFF".into()));
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path).unwrap(), s);
    }

    #[test]
    fn profiles_keep_their_own_values() {
        let mut s = Settings::default();
        assert_eq!(s.profile_names(), ["Movies", "Music", "Shows", "Work"]);
        s.values.insert("video/zoom".into(), Value::Number(0.5));

        assert!(s.switch_profile("Music"));
        assert!(s.values.is_empty());
        s.values.insert("audio/volume".into(), Value::Number(0.8));
        assert!(s.switch_profile("Movies"));
        assert_eq!(s.values.get("video/zoom"), Some(&Value::Number(0.5)));
        assert!(!s.values.contains_key("audio/volume"));
        assert!(!s.switch_profile("Nope"));
        assert_eq!(s.profile, "Movies");

        // A new profile starts from the current values, which the old one keeps.
        assert!(s.new_profile(" Late night "));
        assert_eq!(s.profile, "Late night");
        assert_eq!(s.values.get("video/zoom"), Some(&Value::Number(0.5)));
        assert!(!s.new_profile("Music"));
        assert!(!s.new_profile("  "));
        assert!(s.switch_profile("Music"));
        assert_eq!(s.values.get("audio/volume"), Some(&Value::Number(0.8)));

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.toml");
        s.save(&path).unwrap();
        let back = Settings::load(&path).unwrap();
        assert_eq!(back.profile, "Music");
        assert_eq!(back.profile_names(), ["Late night", "Movies", "Music", "Shows", "Work"]);
        assert_eq!(back.profiles["Movies"].get("video/zoom"), Some(&Value::Number(0.5)));

        assert!(s.rename_profile("Evening"));
        assert_eq!(s.profile, "Evening");
        assert!(!s.rename_profile("Movies"));
        assert!(s.delete_profile());
        assert_ne!(s.profile, "Evening");
        assert!(!s.profile_names().iter().any(|name| name == "Evening"));
    }

    #[test]
    fn row_values_keep_their_type() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.toml");
        fs::write(&path, "[values]\n\"general/theme\" = 2\n\"video/zoom\" = 0.25\n\"general/save-a-log\" = false\n\"general/log-file\" = \"a.log\"\n").unwrap();
        let values = Settings::load(&path).unwrap().values;
        assert_eq!(values["general/theme"], Value::Number(2.0));
        assert_eq!(values["video/zoom"], Value::Number(0.25));
        assert_eq!(values["general/save-a-log"], Value::Bool(false));
        assert_eq!(values["general/log-file"], Value::Text("a.log".into()));
    }

    #[test]
    fn every_shortcut_can_be_read_and_rebound() {
        let mut shortcuts = Shortcuts::default();
        for action in Shortcuts::ACTIONS {
            assert!(shortcuts.get(action).is_some_and(|keys| !keys.is_empty()), "{action}");
            assert!(shortcuts.set(action, "Ctrl+J"));
            assert_eq!(shortcuts.get(action), Some("Ctrl+J"));
        }
        assert_eq!(Shortcuts::ACTIONS.len(), 48);
        assert!(!shortcuts.set("no_such_action", "A"));
        assert_eq!(shortcuts.get("no_such_action"), None);
    }

    #[test]
    fn partial_file_fills_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.toml");
        // `accent` is a key of older files: unknown keys are ignored.
        fs::write(&path, "[general]\nsave_log = true\naccent = \"pink\"\n").unwrap();
        let s = Settings::load(&path).unwrap();
        assert!(s.general.save_log);
        assert_eq!(s.general.language, "en");
        assert_eq!(s.playback, Playback::default());
    }

    #[test]
    fn shortcuts_default_to_figma_and_can_be_overridden() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.toml");
        fs::write(&path, "[shortcuts]\nplay_pause = \"K\"\n").unwrap();
        let shortcuts = Settings::load(&path).unwrap().shortcuts;
        assert_eq!(shortcuts.get("play_pause"), Some("K"));
        assert_eq!(shortcuts.get("toggle_fullscreen"), Some("F"));
        assert_eq!(shortcuts.get("stop"), Some("S"));
        // The onboarding page's keys win over the Keyboard Shortcuts screen's N / P.
        assert_eq!(shortcuts.get("next"), Some(">"));
        assert_eq!(shortcuts.get("previous"), Some("<"));
        assert_eq!(shortcuts.get("snapshot"), Some("Shift+S"));
        assert_eq!(shortcuts.get("record"), Some("Shift+R"));
        assert_eq!(shortcuts.get("no_such_action"), None);
    }

    #[test]
    fn corrupt_file_is_backed_up() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.toml");
        fs::write(&path, "general = [broken").unwrap();
        assert_eq!(Settings::load(&path).unwrap(), Settings::default());
        assert!(path.with_extension("toml.bak").exists());
        assert!(!path.exists());
    }
}
