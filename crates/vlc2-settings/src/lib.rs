//! Typed settings persisted as TOML under the XDG config dir.
//!
//! Sections mirror the Settings window categories from the Figma design.
//! Unknown keys are ignored and missing keys take defaults, so older and
//! newer files both load.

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
    pub onboarding_done: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: VERSION,
            general: General::default(),
            playback: Playback::default(),
            audio: Audio::default(),
            onboarding_done: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Dark,
    Light,
    System,
}

/// The nine accent presets offered by onboarding and General settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Accent {
    #[default]
    Orange,
    Red,
    Olive,
    Green,
    Teal,
    Blue,
    Purple,
    Pink,
    Grey,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    pub language: String,
    pub theme: Theme,
    pub accent: Accent,
    pub show_dialogs: bool,
    pub check_updates: bool,
    pub save_log: bool,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: "en".into(),
            theme: Theme::Dark,
            accent: Accent::Orange,
            show_dialogs: false,
            check_updates: false,
            save_log: false,
        }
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

impl Settings {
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
        s.general.theme = Theme::Light;
        s.general.accent = Accent::Teal;
        s.audio.volume = 55.0;
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path).unwrap(), s);
    }

    #[test]
    fn partial_file_fills_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.toml");
        fs::write(&path, "[general]\naccent = \"pink\"\n").unwrap();
        let s = Settings::load(&path).unwrap();
        assert_eq!(s.general.accent, Accent::Pink);
        assert_eq!(s.general.theme, Theme::Dark);
        assert_eq!(s.playback, Playback::default());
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
