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

/// Key sequences (Qt portable text, e.g. `Ctrl+Right`) per action. Defaults
/// are those of the Figma onboarding page ("Shortcuts"), then the Figma
/// "Keyboard Shortcuts" screen where the page is silent; the rest follow VLC.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shortcuts {
    pub toggle_fullscreen: String,
    pub exit_fullscreen: String,
    pub show_time: String,
    pub show_controls: String,
    pub play_pause: String,
    pub stop: String,
    pub next: String,
    pub previous: String,
    pub next_program: String,
    pub seek_forward: String,
    pub seek_backward: String,
    pub volume_up: String,
    pub volume_down: String,
    pub mute: String,
    pub open_network: String,
    pub open_settings: String,
    pub open_file: String,
    pub open_folder: String,
    pub hide_ui: String,
    pub quit: String,
    pub frame_forward: String,
    pub frame_backward: String,
    pub cycle_subtitles: String,
    pub cycle_audio: String,
    pub toggle_queue: String,
    pub toggle_library: String,
    pub snapshot: String,
    pub record: String,
}

impl Default for Shortcuts {
    fn default() -> Self {
        Self {
            toggle_fullscreen: "F".into(),
            exit_fullscreen: "Esc".into(),
            show_time: "T".into(),
            show_controls: "I".into(),
            play_pause: "Space".into(),
            stop: "S".into(),
            next: ">".into(),
            previous: "<".into(),
            next_program: "X".into(),
            seek_forward: "Right".into(),
            seek_backward: "Left".into(),
            volume_up: "Up".into(),
            volume_down: "Down".into(),
            mute: "M".into(),
            open_network: "Ctrl+N".into(),
            open_settings: "Ctrl+P".into(),
            open_file: "Ctrl+O".into(),
            open_folder: "Ctrl+F".into(),
            hide_ui: "Ctrl+\\".into(),
            quit: "Ctrl+Q".into(),
            frame_forward: ".".into(),
            frame_backward: ",".into(),
            cycle_subtitles: "V".into(),
            cycle_audio: "B".into(),
            toggle_queue: "Q".into(),
            toggle_library: "L".into(),
            snapshot: "Shift+S".into(),
            record: "Shift+R".into(),
        }
    }
}

impl Shortcuts {
    /// The actions, named like their fields.
    pub const ACTIONS: &[&str] = &[
        "toggle_fullscreen",
        "exit_fullscreen",
        "show_time",
        "show_controls",
        "play_pause",
        "stop",
        "next",
        "previous",
        "next_program",
        "seek_forward",
        "seek_backward",
        "volume_up",
        "volume_down",
        "mute",
        "open_network",
        "open_settings",
        "open_file",
        "open_folder",
        "hide_ui",
        "quit",
        "frame_forward",
        "frame_backward",
        "cycle_subtitles",
        "cycle_audio",
        "toggle_queue",
        "toggle_library",
        "snapshot",
        "record",
    ];

    /// Key sequence for an action named like its field (`play_pause`).
    pub fn get(&self, action: &str) -> Option<&str> {
        Some(match action {
            "toggle_fullscreen" => &self.toggle_fullscreen,
            "exit_fullscreen" => &self.exit_fullscreen,
            "show_time" => &self.show_time,
            "show_controls" => &self.show_controls,
            "play_pause" => &self.play_pause,
            "stop" => &self.stop,
            "next" => &self.next,
            "previous" => &self.previous,
            "next_program" => &self.next_program,
            "seek_forward" => &self.seek_forward,
            "seek_backward" => &self.seek_backward,
            "volume_up" => &self.volume_up,
            "volume_down" => &self.volume_down,
            "mute" => &self.mute,
            "open_network" => &self.open_network,
            "open_settings" => &self.open_settings,
            "open_file" => &self.open_file,
            "open_folder" => &self.open_folder,
            "hide_ui" => &self.hide_ui,
            "quit" => &self.quit,
            "frame_forward" => &self.frame_forward,
            "frame_backward" => &self.frame_backward,
            "cycle_subtitles" => &self.cycle_subtitles,
            "cycle_audio" => &self.cycle_audio,
            "toggle_queue" => &self.toggle_queue,
            "toggle_library" => &self.toggle_library,
            "snapshot" => &self.snapshot,
            "record" => &self.record,
            _ => return None,
        })
    }

    /// Binds an action to a key sequence; `false` if there is no such action.
    pub fn set(&mut self, action: &str, keys: &str) -> bool {
        let slot = match action {
            "toggle_fullscreen" => &mut self.toggle_fullscreen,
            "exit_fullscreen" => &mut self.exit_fullscreen,
            "show_time" => &mut self.show_time,
            "show_controls" => &mut self.show_controls,
            "play_pause" => &mut self.play_pause,
            "stop" => &mut self.stop,
            "next" => &mut self.next,
            "previous" => &mut self.previous,
            "next_program" => &mut self.next_program,
            "seek_forward" => &mut self.seek_forward,
            "seek_backward" => &mut self.seek_backward,
            "volume_up" => &mut self.volume_up,
            "volume_down" => &mut self.volume_down,
            "mute" => &mut self.mute,
            "open_network" => &mut self.open_network,
            "open_settings" => &mut self.open_settings,
            "open_file" => &mut self.open_file,
            "open_folder" => &mut self.open_folder,
            "hide_ui" => &mut self.hide_ui,
            "quit" => &mut self.quit,
            "frame_forward" => &mut self.frame_forward,
            "frame_backward" => &mut self.frame_backward,
            "cycle_subtitles" => &mut self.cycle_subtitles,
            "cycle_audio" => &mut self.cycle_audio,
            "toggle_queue" => &mut self.toggle_queue,
            "toggle_library" => &mut self.toggle_library,
            "snapshot" => &mut self.snapshot,
            "record" => &mut self.record,
            _ => return false,
        };
        *slot = keys.to_owned();
        true
    }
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
        assert_eq!(Shortcuts::ACTIONS.len(), 28);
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
