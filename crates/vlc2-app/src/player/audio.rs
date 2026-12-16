//! The audio effects the Settings window sends, as the playback engine takes them.

use std::path::PathBuf;

use crate::settings::Rows;

// Slider position and displayed value at the Figma reference point.
const COMPRESSOR: [(&str, f64, f64); 7] = [
    ("fm5-peak", 0.1424, 0.2),
    ("attack", 0.0696, 25.),
    ("release", 0.1519, 100.),
    ("threshold", 0.6297, -11.),
    ("ratio", 0.3038, 4.),
    ("knee-radius", 0.4873, 5.),
    ("makeup-gain", 0.3228, 7.),
];

pub(super) fn compressor_bands() -> Vec<String> {
    COMPRESSOR.iter().map(|(name, _, _)| name.to_string()).collect()
}

pub(super) fn compressor_value(band: &str, position: f64) -> f64 {
    COMPRESSOR.iter().find(|(name, _, _)| *name == band).map_or(0., |(_, anchor, value)| position / anchor * value)
}

impl Rows {
    fn compressor_params(&self) -> Option<String> {
        let mut touched = false;
        let [peak, attack, release, threshold, ratio, knee, makeup] = COMPRESSOR.map(|(name, anchor, value)| {
            let level = self.number(&format!("audio/compressor/{name}"));
            touched |= level.is_some();
            level.unwrap_or(anchor) / anchor * value
        });
        if !touched {
            return None;
        }
        let threshold = 10_f64.powf(threshold / 20.);
        let detection = if peak >= 0.1 { "peak" } else { "rms" };
        Some(format!(
            "acompressor=threshold={threshold:.4}:ratio={ratio:.2}:attack={attack:.1}:release={release:.1}:knee={knee:.2}:makeup={makeup:.2}:detection={detection}"
        ))
    }

    pub(super) fn effects(&self) -> vlc2_core::AudioEffects {
        let compressor_params = self.compressor_params();
        let spatial = self.on("audio/effects/spatial-audio", false).then(|| {
            match self.text("audio/effects/spatial-audio-mode", "") {
                "Crossfeed" => vlc2_core::Spatial::Crossfeed,
                "Speakers (5.1 upmix)" => vlc2_core::Spatial::Speakers,
                _ => vlc2_core::Spatial::Headphones { sofa: hrtf_file("sofa"), hrir: hrtf_file("wav") },
            }
        });
        vlc2_core::AudioEffects {
            stereo_mode: vlc2_core::StereoMode::from_name(&self.text("audio/stereo-mode", "Stereo").to_lowercase()),
            normalize: self.on("audio/loudness/normalize-loudness", false),
            loudness_target: self.number("audio/loudness/target-level"),
            night_mode: self.on("audio/loudness/night-mode", false),
            compressor: self.on("audio/effects/compressor", false) || compressor_params.is_some(),
            compressor_params,
            stereo_widening: self.on("audio/effects/stereo-widening", false),
            karaoke: self.on("audio/effects/karaoke", false),
            chorus: self.on("audio/effects/chorus-flanger", false),
            pitch: self.number("audio/effects/pitch-shift").unwrap_or_default(),
            two_pass: self.on("audio/effects/two-pass", false),
            spatial,
        }
    }
}

/// An HRTF file for "Spatial audio" on headphones (D-051), by extension: `sofa`
/// for `sofalizer`, `wav` (a multichannel HRIR) for `headphone`. The first in
/// `vlc2/hrtf` under the data folder, else libmysofa's shared folder for SOFA.
/// Whether the library can use it is vlc2-core's choice at runtime.
fn hrtf_file(extension: &str) -> Option<PathBuf> {
    let user = crate::paths::dirs().map(|dirs| dirs.data_dir().join("hrtf"));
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
mod tests {
    use super::*;

    #[test]
    fn settings_drive_audio_effects_and_optional_bands() {
        let rows: Rows = serde_json::from_value(serde_json::json!({
            "audio/stereo-mode":"Left","audio/loudness/normalize-loudness":true,"audio/effects/pitch-shift":"2",
            "audio/effects/spatial-audio":true,"audio/effects/spatial-audio-mode":"Crossfeed",
            "audio/effects/equalizer":true,"audio/effects/equalizer/preamp":0.75,"audio/effects/equalizer/6-khz":0.333,
            "audio/compressor/fm5-peak":0.0,
        }))
        .unwrap();
        let effects = rows.effects();
        assert_eq!(effects.stereo_mode, vlc2_core::StereoMode::Left);
        assert!(effects.normalize && effects.compressor && !effects.karaoke);
        assert_eq!((effects.loudness_target, effects.pitch), (None, 2.0));
        assert_eq!(effects.spatial, Some(vlc2_core::Spatial::Crossfeed));
        assert_eq!(
            effects.compressor_params.unwrap(),
            "acompressor=threshold=0.2818:ratio=4.00:attack=25.0:release=100.0:knee=5.00:makeup=7.00:detection=rms"
        );
        let eq = rows.equalizer().unwrap();
        assert_eq!(eq.preamp, 10.);
        assert_eq!(eq.bands.len(), 10);
        assert_eq!(eq.bands[6], (6000., -6.7));
        assert_eq!(eq.bands[9], (16000., 0.));
        assert_eq!(Rows::default().effects(), vlc2_core::AudioEffects::default());
        assert!(Rows::default().equalizer().is_none());
    }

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
