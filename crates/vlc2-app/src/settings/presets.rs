//! Panel presets snapshot the backing settings, including rows whose panel IDs differ.
//! Keeping the book in a text value preserves profile switching and the scalar TOML format.

use std::collections::BTreeMap;

use vlc2_settings::{Settings, Value};

type Rows = BTreeMap<String, Value>;
type Book = BTreeMap<String, Rows>;

pub(super) struct Presets {
    key: String,
    fields: &'static [&'static str],
    book: Book,
}

impl Presets {
    pub(super) fn read(settings: &Settings, kind: &str) -> Option<Self> {
        let fields: &[&str] = match kind {
            "audio" => &[
                "audio/effects/two-pass",
                "audio/effects/compressor",
                "audio/effects/spatial-audio",
                "audio/effects/stereo-widening",
                "audio/effects/pitch-shift",
                "audio/stereo-mode",
                "audio/effects/equalizer",
                "audio/effects/equalizer-preset",
                "audio/effects/equalizer/",
                "audio/compressor/",
            ],
            "video" => &[
                "video/picture/",
                "video/effects/sharpen",
                "video/overlay/text",
                "video/overlay/position",
                "video/advanced/denoise",
            ],
            "subtitle" => &[
                "subtitles/appearance/font",
                "subtitles/appearance/text-color",
                "subtitles/appearance/outline-color",
                "subtitles/appearance/background",
                "subtitles/appearance/background-opacity",
            ],
            _ => return None,
        };
        let key = format!("player/presets/{kind}");
        let book = match settings.values.get(&key) {
            None => Book::new(),
            Some(Value::Text(text)) => {
                serde_json::from_str(text).inspect_err(|err| tracing::warn!("cannot read {key}: {err}")).ok()?
            }
            Some(_) => {
                tracing::warn!("unexpected preset format at {key}");
                return None;
            }
        };
        Some(Self { key, fields, book })
    }

    fn includes(&self, key: &str) -> bool {
        self.fields.iter().any(|field| key == *field || (field.ends_with('/') && key.starts_with(field)))
    }

    pub(super) fn names(self) -> Vec<String> {
        self.book.into_keys().collect()
    }

    pub(super) fn save(mut self, settings: &mut Settings, name: String) -> bool {
        if name.trim().is_empty() {
            return false;
        }
        let rows = settings
            .values
            .iter()
            .filter(|(key, _)| self.includes(key))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        self.book.insert(name, rows);
        let text = serde_json::to_string(&self.book).expect("preset rows contain only scalar settings");
        settings.values.insert(self.key, Value::Text(text));
        true
    }

    pub(super) fn apply(&self, settings: &mut Settings, name: &str) -> bool {
        let rows = self.book.get(name);
        if !name.is_empty() && rows.is_none() {
            return false;
        }
        settings.values.retain(|key, _| !self.includes(key));
        if let Some(rows) = rows {
            for (key, value) in rows {
                if self.includes(key) {
                    settings.values.insert(key.clone(), value.clone());
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restart_restore_and_default_use_backing_keys_and_leave_other_settings_alone() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.toml");
        let mut settings = Settings::default();
        let level = "audio/effects/equalizer/60-hz";
        let pitch = "audio/effects/pitch-shift";
        let volume = "audio/volume/maximum-volume";
        settings.values.insert(level.into(), Value::Number(0.7));
        settings.values.insert(pitch.into(), Value::Text("-3".into()));
        let audio = Presets::read(&settings, "audio").unwrap();
        assert!(audio.save(&mut settings, "Studio".into()));
        settings.values.remove(level);
        settings.values.insert(volume.into(), Value::Number(0.2));
        settings.values.insert("audio/effects/two-pass".into(), Value::Bool(true));
        settings.save(&path).unwrap();
        let mut settings = Settings::load(&path).unwrap();
        let audio = Presets::read(&settings, "audio").unwrap();
        assert!(!audio.apply(&mut settings, "missing"));
        assert!(settings.values.contains_key("audio/effects/two-pass"));
        assert!(audio.apply(&mut settings, "Studio"));
        assert_eq!(settings.values[level], Value::Number(0.7));
        assert!(!settings.values.contains_key("audio/effects/two-pass"));
        assert!(audio.apply(&mut settings, ""));
        assert!(!settings.values.contains_key(pitch));
        assert_eq!(settings.values[volume], Value::Number(0.2));
        assert_eq!(audio.names(), ["Studio"]);
    }

    #[test]
    fn replacing_a_named_preset_preserves_the_other_panels() {
        let mut settings = Settings::default();
        let key = "subtitles/appearance/font";
        for font in ["First", "Second"] {
            settings.values.insert(key.into(), Value::Text(font.into()));
            Presets::read(&settings, "subtitle").unwrap().save(&mut settings, "Cinema".into());
        }
        settings.values.remove(key);
        let subtitle = Presets::read(&settings, "subtitle").unwrap();
        assert!(subtitle.apply(&mut settings, "Cinema"));
        assert_eq!(settings.values[key], Value::Text("Second".into()));
        assert_eq!(subtitle.names(), ["Cinema"]);
        assert!(Presets::read(&settings, "video").unwrap().names().is_empty());
    }
}
