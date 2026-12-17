//! The player owns playback policy. A single settings snapshot crosses the Qt bridge
//! so applying a group of options does not re-enter the settings object.
use std::collections::BTreeSet;

use super::PlayerBridge;

mod options;
pub(super) mod panel;

use crate::settings::Rows;

impl Rows {
    fn logging_configured(&self) -> bool {
        [
            "general/diagnostics/save-a-log",
            "general/diagnostics/log-file",
            "general/diagnostics/log-format",
            "general/diagnostics/log-details",
        ]
        .iter()
        .any(|key| self.has(key))
    }
}

#[derive(Default)]
pub(super) struct Applied {
    options: BTreeSet<String>,
    crop: Option<f64>,
    device: Option<String>,
    devices: Vec<vlc2_core::AudioDevice>,
    started: bool,
}

impl Applied {
    // Only reset options the app has actually sent. This also handles restoring a preset
    // with fewer rows than the previous preset, without resetting unrelated CLI flags.
    fn update(&mut self, rows: &Rows, language: &str, session: Vec<(&str, &str)>) -> options::Options {
        let mut options = rows.options(language);
        let current: BTreeSet<_> = options.iter().map(|(key, _)| key.clone()).collect();
        for key in self.options.difference(&current) {
            let value = match key.as_str() {
                "hr-seek" | "sub-bold" | "shuffle" | "framedrop" | "video-unscaled" | "replaygain" | "loop-file"
                | "loop-playlist" => "no",
                "hue" | "brightness" | "contrast" | "saturation" | "gamma" | "sharpen" | "audio-delay"
                | "sub-delay" | "sub-shadow-offset" | "video-zoom" | "panscan" => "0",
                "sub-visibility" | "sub-scale-by-window" => "yes",
                "sub-scale" | "sub-outline-size" => "1",
                "volume-max" => "130",
                "video-aspect-override" => "-1",
                "vid" | "aid" | "sid" => "auto",
                "video-crop" | "sub-file-paths" | "http-proxy" => "",
                "sub-font" => "sans-serif",
                "sub-color" => "1/1/1/1",
                "sub-outline-color" => "0/0/0/1",
                "sub-border-style" => "outline-and-shadow",
                "sub-back-color" => "0/0/0/0.690",
                _ => continue,
            };
            options.push((key.clone(), value.into()));
        }
        self.options = current;
        options.extend(session.into_iter().map(|(name, value)| (name.to_owned(), value.to_owned())));
        if !self.started {
            options.extend(rows.startup());
            self.started = true;
        }
        options
    }
}

impl PlayerBridge {
    pub(super) fn audio_devices_changed(&mut self, devices: Vec<vlc2_core::AudioDevice>) {
        self.preferences.devices = devices;
        self.apply_audio_device();
    }

    // mpv reports devices again after selection. Don't issue a second command for the same device.
    fn apply_audio_device(&mut self) {
        let devices = &self.preferences.devices;
        let Some(choice) = self.preferences.device.as_deref() else { return };
        let name = if choice == "System default" {
            Some("auto")
        } else {
            devices.iter().find(|device| device.description == choice).map(|device| device.name.as_str())
        };
        if let Some(name) = name
            && !devices.iter().any(|d| d.selected && d.name == name)
        {
            self.set_audio_device(name.to_owned());
        }
    }

    pub(super) fn apply_preferences(&mut self, rows: &Rows, language: &str) {
        if self.player.is_none() {
            return;
        }
        let crop = rows.choice("video/framing/crop").map(options::aspect);
        if crop.is_some() || self.preferences.crop.is_some() {
            self.crop_to(crop.unwrap_or_default());
        }
        self.preferences.crop = crop;
        self.open_policy = super::controls::OpenPolicy::from_rows(rows);
        self.apply_audio(rows);
        self.preferences.device = rows.choice("audio/output/output-device").map(str::to_owned);
        self.apply_audio_device();
        self.set_video_extras(
            rows.text("video/overlay/text", "").into(),
            rows.text("video/overlay/position", "Bottom").into(),
            rows.number("video/advanced/denoise").unwrap_or_default(),
            crate::context::font_directory()
                .map(|dir| dir.join("Inter-Regular.ttf").display().to_string())
                .unwrap_or_default(),
        );
        self.set_visualizer(
            rows.text("audio/visualization/visualizer", "Disabled").into(),
            rows.text("audio/visualization/visualization-size", "Match window").into(),
        );
        self.set_subtitle_timeline(rows.on("player/playback/subtitle-timeline", false));
        self.set_pause_for_others(rows.on("playback/startup/pause-when-another-app-uses-audio", false));
        self.set_keep_awake(rows.on("video/output/stop-the-screensaver-during-playback", true));
        if rows.has("video/deinterlacing/deinterlacing") || rows.has("video/deinterlacing/method") {
            self.set_deinterlace(
                rows.text("video/deinterlacing/deinterlacing", "Automatic").into(),
                rows.text("video/deinterlacing/method", "Automatic").into(),
            );
        }
        if rows.logging_configured() {
            let path = match (
                rows.on("general/diagnostics/save-a-log", true),
                rows.text("general/diagnostics/log-file", ""),
            ) {
                (false, _) => String::new(),
                (true, "") => vlc2_settings::Settings::default_path()
                    .map(|p| p.with_file_name("vlc2.log").display().to_string())
                    .unwrap_or_default(),
                (true, path) => path.to_owned(),
            };
            self.set_log(
                path,
                rows.text("general/diagnostics/log-format", "") == "JSON",
                rows.text("general/diagnostics/log-details", "Errors only").into(),
            );
        }
        let options = self.preferences.update(rows, language, crate::args::get().session_options());
        for (key, value) in options {
            self.set_option(key, value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::BTreeMap;

    #[test]
    fn startup_caps_volume_once_and_cli_flags_win() {
        let rows: Rows = serde_json::from_value(json!({
            "playback/order/repeat":"One","playback/order/shuffle":false,
            "playback/startup/default-playback-speed":1.0,"audio/volume/startup-volume":1
        }))
        .unwrap();
        let mut applied = Applied::default();
        let first: BTreeMap<_, _> = applied.update(&rows, "en", vec![("shuffle", "yes")]).into_iter().collect();
        assert_eq!(first["speed"], "2");
        assert_eq!(first["volume"], "130");
        assert_eq!(first["shuffle"], "yes");
        assert_eq!(first["loop-file"], "inf");
        let second: BTreeMap<_, _> = applied.update(&Rows::default(), "en", vec![]).into_iter().collect();
        assert!(!second.contains_key("volume"));
        assert!(!second.contains_key("speed"));
        assert_eq!(second["loop-file"], "no");
    }

    #[test]
    fn neutral_picture_sliders_and_missing_profile_rows() {
        let rows: Rows = serde_json::from_value(
            json!({"video/picture/saturation":0.3269,"video/picture/gamma":0.0833,"video/picture/hue":0.0}),
        )
        .unwrap();
        let mut applied = Applied::default();
        let first: BTreeMap<_, _> = applied.update(&rows, "en", vec![]).into_iter().collect();
        assert_eq!(first["gamma"], "0");
        assert_eq!(first["saturation"], "0");
        assert_eq!(first["hue"], "-100");
        let next: BTreeMap<_, _> = applied.update(&Rows::default(), "en", vec![]).into_iter().collect();
        assert_eq!(next["hue"], "0");
        assert!(!next.contains_key("contrast"));
    }
}
