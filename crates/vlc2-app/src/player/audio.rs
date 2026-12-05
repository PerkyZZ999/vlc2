//! The audio effects the Settings window sends, as the playback engine takes them.

use std::path::PathBuf;

/// The audio effects as the Settings window sends them (see `setAudioFilters`).
#[derive(Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct EffectsJson {
    stereo_mode: Option<String>,
    normalize: bool,
    loudness_target: Option<f64>,
    night_mode: bool,
    compressor: bool,
    compressor_params: Option<String>,
    stereo_widening: bool,
    karaoke: bool,
    chorus: bool,
    pitch: Option<f64>,
    two_pass: bool,
    spatial: Option<String>,
}

impl EffectsJson {
    pub(super) fn effects(self) -> vlc2_core::AudioEffects {
        vlc2_core::AudioEffects {
            stereo_mode: vlc2_core::StereoMode::from_name(self.stereo_mode.as_deref().unwrap_or_default()),
            normalize: self.normalize,
            loudness_target: self.loudness_target,
            night_mode: self.night_mode,
            compressor: self.compressor,
            compressor_params: self.compressor_params.filter(|text| !text.is_empty()),
            stereo_widening: self.stereo_widening,
            karaoke: self.karaoke,
            chorus: self.chorus,
            pitch: self.pitch.unwrap_or(0.0),
            two_pass: self.two_pass,
            spatial: match self.spatial.as_deref() {
                Some("headphones") => {
                    Some(vlc2_core::Spatial::Headphones { sofa: hrtf_file("sofa"), hrir: hrtf_file("wav") })
                }
                Some("crossfeed") => Some(vlc2_core::Spatial::Crossfeed),
                Some("speakers") => Some(vlc2_core::Spatial::Speakers),
                _ => None,
            },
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
    fn effects_json_reads_the_settings_windows_fields() {
        let json = r#"{"stereoMode":"left","normalize":true,"loudnessTarget":null,"compressorParams":"","pitch":2,"spatial":"crossfeed"}"#;
        let effects = serde_json::from_str::<EffectsJson>(json).unwrap().effects();
        assert_eq!(effects.stereo_mode, vlc2_core::StereoMode::Left);
        assert!(effects.normalize && !effects.karaoke);
        assert_eq!((effects.loudness_target, effects.compressor_params, effects.pitch), (None, None, 2.0));
        assert_eq!(effects.spatial, Some(vlc2_core::Spatial::Crossfeed));
        assert_eq!(EffectsJson::default().effects(), vlc2_core::AudioEffects::default());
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
