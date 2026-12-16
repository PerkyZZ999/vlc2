//! The settings window and playback panel share the same ten-band equalizer.
//! Applying a preset changes all bands in a single settings transaction.

use super::{Rows, Settings, Value};

const BANDS: [(&str, f64); 10] = [
    ("60-hz", 60.),
    ("170-hz", 170.),
    ("310-hz", 310.),
    ("600-hz", 600.),
    ("1-khz", 1000.),
    ("3-khz", 3000.),
    ("6-khz", 6000.),
    ("12-khz", 12000.),
    ("14-khz", 14000.),
    ("16-khz", 16000.),
];
const ENABLED: &str = "audio/effects/equalizer";
const PRESET: &str = "audio/effects/equalizer-preset";

// VLC's ten-band tables, in dB, ordered by frequency.
fn gains(name: &str) -> Option<[f64; 10]> {
    Some(match name {
        "None" | "Flat" => [0.; 10],
        "Classical" => [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -7.2, -7.2, -7.2, -9.6],
        "Club" => [0.0, 0.0, 8.0, 5.6, 5.6, 5.6, 3.2, 0.0, 0.0, 0.0],
        "Dance" => [9.6, 7.2, 2.4, 0.0, 0.0, -5.6, -7.2, -7.2, 0.0, 0.0],
        "Full base" => [-8.0, 9.6, 9.6, 5.6, 1.6, -4.0, -8.0, -10.4, -11.2, -11.2],
        "Full base & treble" => [7.2, 5.6, 0.0, -7.2, -4.8, 1.6, 8.0, 11.2, 12.0, 12.0],
        "Full treble" => [-9.6, -9.6, -9.6, -4.0, 2.4, 11.2, 16.0, 16.0, 16.0, 16.8],
        "Headphones" => [4.8, 11.2, 5.6, -3.2, -2.4, 1.6, 4.8, 9.6, 12.8, 14.4],
        "Large hall" => [10.4, 10.4, 5.6, 5.6, 0.0, -4.8, -4.8, -4.8, 0.0, 0.0],
        "Live" => [-4.8, 0.0, 4.0, 5.6, 5.6, 5.6, 4.0, 2.4, 2.4, 2.4],
        "Party" => [7.2, 7.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 7.2, 7.2],
        "Pop" => [-1.6, 4.8, 7.2, 8.0, 5.6, 0.0, -2.4, -2.4, -1.6, -1.6],
        "Reggae" => [0.0, 0.0, 0.0, -5.6, 0.0, 6.4, 6.4, 0.0, 0.0, 0.0],
        "Rock" => [8.0, 4.8, -5.6, -8.0, -3.2, 4.0, 8.8, 11.2, 11.2, 11.2],
        "Ska" => [-2.4, -4.8, -4.0, 0.0, 4.0, 5.6, 8.8, 9.6, 11.2, 9.6],
        "Soft" => [4.8, 1.6, 0.0, -2.4, 0.0, 4.0, 8.0, 9.6, 11.2, 12.0],
        "Soft rock" => [4.0, 4.0, 2.4, 0.0, -4.0, -5.6, -3.2, 0.0, 2.4, 8.8],
        "Techno" => [8.0, 5.6, 0.0, -5.6, -4.8, 0.0, 8.0, 9.6, 9.6, 8.8],
        _ => return None,
    })
}

pub(super) fn select(settings: &mut Settings, name: String, from_panel: bool) -> bool {
    let Some(gains) = gains(&name) else {
        return false;
    };
    // "None" on the panel bypasses the filter but keeps the user's sliders.
    if from_panel {
        settings.values.insert(ENABLED.into(), Value::Bool(name != "None"));
        if name == "None" {
            return true;
        }
    }
    settings.values.insert(PRESET.into(), Value::Text(name));
    settings.values.insert(format!("{ENABLED}/preamp"), Value::Number(0.5));
    for ((key, _), gain) in BANDS.into_iter().zip(gains) {
        settings.values.insert(format!("{ENABLED}/{key}"), Value::Number(gain / 40. + 0.5));
    }
    true
}

impl Rows {
    pub(crate) fn equalizer(&self) -> Option<vlc2_core::Equalizer> {
        if !self.on(ENABLED, false) {
            return None;
        }
        let gain = |band: &str| {
            let level = self.number(&format!("{ENABLED}/{band}")).unwrap_or(0.5);
            ((level * 2. - 1.) * 200. + 0.5).floor() / 10.
        };
        let bands = BANDS.into_iter().map(|(key, hz)| (hz, gain(key))).collect();
        Some(vlc2_core::Equalizer { preamp: gain("preamp"), bands })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_settings_share_levels_but_only_panel_toggles_filter() {
        let mut settings = Settings::default();
        assert!(select(&mut settings, "Rock".into(), false));
        assert!(Rows(settings.values.clone()).equalizer().is_none());
        assert!(select(&mut settings, "Rock".into(), true));
        let eq = Rows(settings.values.clone()).equalizer().unwrap();
        assert_eq!(eq.preamp, 0.);
        assert_eq!(eq.bands[0], (60., 8.));
        assert_eq!(eq.bands[3], (600., -8.));
        assert!(select(&mut settings, "None".into(), true));
        assert!(Rows(settings.values.clone()).equalizer().is_none());
        assert_eq!(settings.values[PRESET], Value::Text("Rock".into()));
        assert!(!select(&mut settings, "unknown".into(), true));
    }
}
