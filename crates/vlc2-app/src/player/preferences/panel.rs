//! Session-only controls in the player. Dropdown indices avoid matching translated labels.
use vlc2_settings::Value;

use super::{PlayerBridge, options};

fn option(key: &str, value: &Value, index: i32) -> Option<(&'static str, String)> {
    use Value::{Bool, Number, Text};
    Some(match (key, value) {
        ("video/defaults/hdr", _) => (
            "target-colorspace-hint",
            match index {
                1 => "yes",
                2 => "no",
                _ => "auto",
            }
            .into(),
        ),
        ("video/defaults/resolution", Text(choice)) => ("ytdl-format", options::quality(choice)),
        ("video/defaults/zoom", _) if (0..4).contains(&index) => ("video-zoom", (index - 2).to_string()),
        ("video/defaults/aspect-ratio", Text(choice)) => {
            ("video-aspect-override", if index == 0 { "-1".into() } else { choice.clone() })
        }
        ("video/defaults/rotate", Number(angle)) => ("video-rotate", angle.to_string()),
        ("subtitle/synchronization/subtitle-track-delay", Number(level)) => ("sub-delay", delay(*level)),
        ("audio/synchronization/audio-track-delay", Number(level)) => ("audio-delay", delay(*level)),
        ("subtitle/synchronization/subtitle-speed", Number(level)) => {
            ("sub-speed", format!("{:.3}", 2_f64.powf(level * 2. - 1.)))
        }
        ("subtitle/appearance/size-values", Number(v)) => {
            ("sub-scale-by-window", if *v == 1. { "no" } else { "yes" }.into())
        }
        // Figma's neutral thumb positions are 60.23% for size and 66.76% for thickness.
        ("subtitle/appearance/font-size", Number(v)) => ("sub-scale", (v / 0.6023).to_string()),
        ("subtitle/appearance/outline-thickness", Number(v)) => ("sub-outline-size", (3. * v / 0.6676).to_string()),
        ("subtitle/appearance/subtitle-offset", Number(v)) => ("sub-margin-y", (22. + v).to_string()),
        ("subtitle/appearance/embedded-sub-format", Bool(on)) => {
            ("sub-ass-override", if *on { "scale" } else { "force" }.into())
        }
        _ => return None,
    })
}

fn delay(level: f64) -> String {
    ((level * 2. - 1.) * 10.).to_string()
}

pub(in crate::player) fn edge_crop(width: u32, height: u32, top: u32, bottom: u32, left: u32, right: u32) -> String {
    if width < 2 || height < 2 || [top, bottom, left, right] == [0; 4] {
        return String::new();
    }
    let w = width.saturating_sub(left).saturating_sub(right).max(2);
    let h = height.saturating_sub(top).saturating_sub(bottom).max(2);
    format!("{w}:{h}:{left}:{top}")
}

impl PlayerBridge {
    pub(in crate::player) fn panel_change(&mut self, key: &str, value: Value, index: i32) {
        match (key, &value) {
            ("video/defaults/crop", Value::Text(choice)) => {
                let ratio =
                    if index == 0 { self.preferences.crop.unwrap_or_default() } else { options::aspect(choice) };
                self.crop_to(ratio);
            }
            ("video/defaults/flip", Value::Number(mode)) => {
                let filter = match *mode {
                    1. => "hflip",
                    2. => "vflip",
                    _ => "",
                };
                self.set_flip(filter.into());
            }
            _ => {
                if let Some((option, value)) = option(key, &value, index) {
                    self.set_option(option.into(), value);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Value::{Number, Text};

    #[test]
    fn dropdowns_use_the_selected_position_and_shared_quality_rule() {
        let translated = Text("Activé".into());
        assert_eq!(option("video/defaults/hdr", &translated, 1), Some(("target-colorspace-hint", "yes".into())));
        assert_eq!(option("video/defaults/zoom", &translated, 2), Some(("video-zoom", "0".into())));
        assert_eq!(option("video/defaults/resolution", &Text("720p".into()), 4).unwrap().1, options::quality("720p"));
        assert!(option("unexpected", &translated, 0).is_none());
    }

    #[test]
    fn neutral_slider_values_and_cropped_dimensions() {
        assert_eq!(option("subtitle/appearance/font-size", &Number(0.6023), -1).unwrap().1, "1");
        assert_eq!(option("audio/synchronization/audio-track-delay", &Number(0.25), -1).unwrap().1, "-5");
        assert_eq!(option("subtitle/synchronization/subtitle-speed", &Number(0.5), -1).unwrap().1, "1.000");
        assert_eq!(edge_crop(1280, 720, 8, 16, 24, 32), "1224:696:24:8");
        assert_eq!(edge_crop(1280, 720, 0, 0, 0, 0), "");
        assert_eq!(edge_crop(0, 0, 8, 0, 0, 0), "");
        assert_eq!(edge_crop(8, 8, 8, 8, 8, 8), "2:2:8:8");
    }
}
