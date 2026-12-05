//! The audio effects of the settings as an mpv `af` filter chain.

use crate::has_filter;

/// Equalizer gains in dB: a preamp and one peaking band, an octave wide, per frequency in Hz.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Equalizer {
    pub preamp: f64,
    pub bands: Vec<(f64, f64)>,
}

/// How the two channels of stereo sound reach the speakers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum StereoMode {
    #[default]
    Stereo,
    /// Both channels mixed into each.
    Mono,
    /// The left channel on both sides.
    Left,
    /// The right channel on both sides.
    Right,
    /// Left and right swapped.
    Reverse,
}

impl StereoMode {
    /// The mode named "mono", "left", "right" or "reverse"; anything else is plain stereo.
    pub fn from_name(name: &str) -> Self {
        match name {
            "mono" => Self::Mono,
            "left" => Self::Left,
            "right" => Self::Right,
            "reverse" => Self::Reverse,
            _ => Self::Stereo,
        }
    }

    /// The lavfi `pan` filter for the mode; none for plain stereo.
    fn pan(self) -> Option<&'static str> {
        match self {
            Self::Stereo => None,
            Self::Mono => Some("pan=stereo|c0=0.5*c0+0.5*c1|c1=0.5*c0+0.5*c1"),
            Self::Left => Some("pan=stereo|c0=c0|c1=c0"),
            Self::Right => Some("pan=stereo|c0=c1|c1=c1"),
            Self::Reverse => Some("pan=stereo|c0=c1|c1=c0"),
        }
    }
}

/// "Spatial audio" (D-051), after VLC 3's `spatialaudio` and `headphone` modules.
/// Each mode takes the best filter the linked libavfilter has and ends on `pan`,
/// which every build carries, so it never asks mpv for a filter it lacks.
#[derive(Debug, Clone, PartialEq)]
pub enum Spatial {
    /// Speakers around a listener on headphones: `sofalizer` with a SOFA HRTF
    /// (VLC 3's binaural mode), else `headphone` with a multichannel HRIR WAV,
    /// else `bs2b` crossfeed ("cmoy", closest to VLC 3's headphone mixer), else
    /// `crossfeed`, else a `pan` crossfeed.
    Headphones { sofa: Option<std::path::PathBuf>, hrir: Option<std::path::PathBuf> },
    /// A light crossfeed only, for plain stereo on headphones.
    Crossfeed,
    /// Stereo spread to 5.1 for a speaker setup: `surround`, else a `pan` upmix.
    Speakers,
}

/// A crossfeed out of `pan` alone: a fifth of each side into the other.
const PAN_CROSSFEED: &str = "pan=stereo|c0=0.8*c0+0.2*c1|c1=0.8*c1+0.2*c0";
/// A 5.1 upmix out of `pan` alone.
const PAN_UPMIX: &str = "pan=5.1|FL=c0|FR=c1|FC=0.5*c0+0.5*c1|LFE=0.5*c0+0.5*c1|BL=0.7*c0|BR=0.7*c1";

fn usable(path: &Option<std::path::PathBuf>) -> Option<&std::path::Path> {
    path.as_deref().filter(|path| usable_in_graph(path))
}

impl Spatial {
    /// The filter for this mode out of those `has` says the library provides.
    pub fn filter(&self, has: &dyn Fn(&str) -> bool) -> String {
        match self {
            Self::Headphones { sofa, hrir } => {
                if let Some(path) = usable(sofa).filter(|_| has("sofalizer")) {
                    format!("sofalizer=sofa={}:type=freq:radius=1", path.display())
                } else if let Some(path) =
                    usable(hrir).filter(|_| ["headphone", "amovie", "aformat"].iter().all(|f| has(f)))
                {
                    format!(
                        "aformat=channel_layouts=stereo[s];amovie={}[h];[s][h]headphone=map=FL|FR:hrir=multich",
                        path.display()
                    )
                } else if has("bs2b") {
                    "bs2b=profile=cmoy".to_owned()
                } else {
                    Self::Crossfeed.filter(has)
                }
            }
            Self::Crossfeed if has("crossfeed") => "crossfeed".to_owned(),
            Self::Crossfeed if has("bs2b") => "bs2b".to_owned(),
            Self::Crossfeed => PAN_CROSSFEED.to_owned(),
            Self::Speakers if has("surround") => "surround=chl_out=5.1".to_owned(),
            Self::Speakers => PAN_UPMIX.to_owned(),
        }
    }
}

/// Whether a path can sit in an mpv `lavfi=[...]` graph without escaping.
fn usable_in_graph(path: &std::path::Path) -> bool {
    path.to_str()
        .is_some_and(|text| !text.is_empty() && !text.contains([',', ':', '[', ']', '\'', '\\', '=', ';', ' ']))
}

/// The audio effects of the settings, applied around the equalizer.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AudioEffects {
    pub stereo_mode: StereoMode,
    pub normalize: bool,
    /// The loudness normalisation aims at, in LUFS (-70 to -5); `None` keeps the filter's -24.
    pub loudness_target: Option<f64>,
    pub night_mode: bool,
    pub compressor: bool,
    /// Full `acompressor=…` filter when the player's compressor section set its own numbers.
    /// Absent keeps ffmpeg's defaults (`acompressor` with no arguments).
    pub compressor_params: Option<String>,
    pub stereo_widening: bool,
    /// Removes what is centred in a stereo mix, usually the voice.
    pub karaoke: bool,
    pub chorus: bool,
    /// Pitch shift in semitones.
    pub pitch: f64,
    /// Runs the equalizer twice, for twice its effect.
    pub two_pass: bool,
    pub spatial: Option<Spatial>,
}

/// mpv's `af` value for the effects and the equalizer; empty when nothing changes the sound.
pub fn audio_filters(effects: &AudioEffects, equalizer: Option<&Equalizer>) -> String {
    audio_filters_with(effects, equalizer, &has_filter)
}

/// [`audio_filters`] with the filters `has` says the library provides.
pub(crate) fn audio_filters_with(
    effects: &AudioEffects,
    equalizer: Option<&Equalizer>,
    has: &dyn Fn(&str) -> bool,
) -> String {
    let mut filters = Vec::new();
    if effects.normalize {
        filters.push(match effects.loudness_target.filter(|lufs| (-70.0..=-5.0).contains(lufs)) {
            Some(lufs) => format!("loudnorm=I={lufs}"),
            None => "loudnorm".to_owned(),
        });
    }
    let mut chain: Vec<String> = effects.stereo_mode.pan().into_iter().map(str::to_owned).collect();
    if let Some(equalizer) = equalizer {
        let mut bands = Vec::new();
        if equalizer.preamp != 0.0 {
            bands.push(format!("volume={:.1}dB", equalizer.preamp));
        }
        bands.extend(
            equalizer
                .bands
                .iter()
                .filter(|(_, gain)| *gain != 0.0)
                .map(|(frequency, gain)| format!("equalizer=f={frequency}:t=o:w=1:g={gain:.1}")),
        );
        let passes = if effects.two_pass { 2 } else { 1 };
        for _ in 0..passes {
            chain.extend(bands.iter().cloned());
        }
    }
    if effects.karaoke {
        chain.push("pan=stereo|c0=c0-c1|c1=c1-c0".to_owned());
    }
    if effects.stereo_widening {
        chain.push("stereowiden".to_owned());
    }
    if effects.chorus {
        chain.push("chorus=0.5:0.9:50|60:0.4|0.32:0.25|0.4:2|1.3".to_owned());
    }
    if let Some(spatial) = &effects.spatial {
        chain.push(spatial.filter(has));
    }
    if effects.compressor {
        chain.push(effects.compressor_params.clone().unwrap_or_else(|| "acompressor".to_owned()));
    }
    // Night mode: loud passages pressed down hard, the whole raised again.
    if effects.night_mode {
        chain.push("acompressor=threshold=0.05:ratio=10:attack=5:release=300:makeup=4".to_owned());
    }
    if !chain.is_empty() {
        filters.push(format!("lavfi=[{}]", chain.join(",")));
    }
    // libavfilter's `rubberband` needs librubberband; without it the pitch is left
    // alone (the app says so, `pitch_unavailable`) rather than silencing mpv.
    if effects.pitch != 0.0 && has("rubberband") {
        filters.push(format!("lavfi=[rubberband=pitch={:.4}]", 2f64.powf(effects.pitch / 12.0)));
    }
    filters.join(",")
}

/// Whether `effects` asks for a pitch shift this libavfilter cannot do.
pub fn pitch_unavailable(effects: &AudioEffects) -> bool {
    pitch_unavailable_with(effects, &has_filter)
}

/// [`pitch_unavailable`] with the filters `has` says the library provides.
fn pitch_unavailable_with(effects: &AudioEffects, has: &dyn Fn(&str) -> bool) -> bool {
    effects.pitch != 0.0 && !has("rubberband")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::only;

    #[test]
    fn audio_filters_chain_normalisation_and_the_changed_bands() {
        let none = AudioEffects::default();
        let normalize = AudioEffects { normalize: true, ..AudioEffects::default() };
        let flat = Equalizer { preamp: 0.0, bands: vec![(60.0, 0.0), (1000.0, 0.0)] };
        assert_eq!(audio_filters(&none, None), "");
        assert_eq!(audio_filters(&none, Some(&flat)), "");
        assert_eq!(audio_filters(&normalize, Some(&flat)), "loudnorm");
        let target = |lufs| AudioEffects { loudness_target: Some(lufs), ..normalize.clone() };
        assert_eq!(audio_filters(&target(-16.0), None), "loudnorm=I=-16");
        assert_eq!(audio_filters(&target(1.0), None), "loudnorm", "a target outside -70..-5 keeps the default");
        assert_eq!(
            audio_filters(&AudioEffects { loudness_target: Some(-16.0), ..none.clone() }, None),
            "",
            "no target without normalisation"
        );

        let shaped = Equalizer { preamp: -3.0, bands: vec![(60.0, 4.5), (170.0, 0.0), (16000.0, -12.0)] };
        assert_eq!(
            audio_filters(&none, Some(&shaped)),
            "lavfi=[volume=-3.0dB,equalizer=f=60:t=o:w=1:g=4.5,equalizer=f=16000:t=o:w=1:g=-12.0]"
        );
        assert_eq!(
            audio_filters(&normalize, Some(&Equalizer { preamp: 0.0, bands: vec![(600.0, 2.0)] })),
            "loudnorm,lavfi=[equalizer=f=600:t=o:w=1:g=2.0]"
        );
        assert_eq!(audio_filters(&normalize, None), "loudnorm");
    }

    #[test]
    fn audio_effects_join_the_chain_in_order() {
        let band = Equalizer { preamp: 0.0, bands: vec![(600.0, 2.0)] };
        let two_pass = AudioEffects { two_pass: true, ..AudioEffects::default() };
        assert_eq!(
            audio_filters(&two_pass, Some(&band)),
            "lavfi=[equalizer=f=600:t=o:w=1:g=2.0,equalizer=f=600:t=o:w=1:g=2.0]"
        );
        assert_eq!(audio_filters(&two_pass, None), "", "two-pass alone changes nothing");

        let all = AudioEffects {
            stereo_mode: StereoMode::Stereo,
            normalize: true,
            loudness_target: None,
            night_mode: true,
            compressor: true,
            compressor_params: None,
            stereo_widening: true,
            karaoke: true,
            chorus: true,
            pitch: 12.0,
            two_pass: false,
            spatial: None,
        };
        assert_eq!(
            audio_filters_with(&all, None, &|_| true),
            "loudnorm,lavfi=[pan=stereo|c0=c0-c1|c1=c1-c0,stereowiden,chorus=0.5:0.9:50|60:0.4|0.32:0.25|0.4:2|1.3,acompressor,\
             acompressor=threshold=0.05:ratio=10:attack=5:release=300:makeup=4],lavfi=[rubberband=pitch=2.0000]"
        );
        let down = AudioEffects { pitch: -12.0, ..AudioEffects::default() };
        assert_eq!(audio_filters_with(&down, None, &|_| true), "lavfi=[rubberband=pitch=0.5000]");
        assert_eq!(audio_filters_with(&down, None, &|f| f != "rubberband"), "", "no rubberband: the pitch is skipped");
        assert!(pitch_unavailable_with(&down, &|f| f != "rubberband") && !pitch_unavailable_with(&down, &|_| true));
        assert!(!pitch_unavailable_with(&AudioEffects::default(), &|_| false), "no pitch, nothing to say");

        // The stereo mode comes first, so the effects work on what the speakers will get.
        let swapped = AudioEffects { stereo_mode: StereoMode::Reverse, compressor: true, ..AudioEffects::default() };
        assert_eq!(audio_filters(&swapped, None), "lavfi=[pan=stereo|c0=c1|c1=c0,acompressor]");
        let mono = AudioEffects { stereo_mode: StereoMode::Mono, ..AudioEffects::default() };
        assert_eq!(audio_filters(&mono, None), "lavfi=[pan=stereo|c0=0.5*c0+0.5*c1|c1=0.5*c0+0.5*c1]");
        let left = AudioEffects { stereo_mode: StereoMode::Left, ..AudioEffects::default() };
        assert_eq!(audio_filters(&left, None), "lavfi=[pan=stereo|c0=c0|c1=c0]");
        let right = AudioEffects { stereo_mode: StereoMode::Right, ..AudioEffects::default() };
        assert_eq!(audio_filters(&right, None), "lavfi=[pan=stereo|c0=c1|c1=c1]");
    }

    #[test]
    fn spatial_audio_picks_the_best_filter_the_library_has() {
        let all = only(&["sofalizer", "headphone", "amovie", "aformat", "bs2b", "crossfeed", "surround"]);
        let with = |spatial: Spatial, has: &dyn Fn(&str) -> bool| {
            audio_filters_with(&AudioEffects { spatial: Some(spatial), ..AudioEffects::default() }, None, has)
        };
        let phones = |sofa: Option<&str>, hrir: Option<&str>| Spatial::Headphones {
            sofa: sofa.map(Into::into),
            hrir: hrir.map(Into::into),
        };
        let sofa = Some("/usr/share/libmysofa/default.sofa");
        let hrir = Some("/data/hrir.wav");
        assert_eq!(
            with(phones(sofa, hrir), &all),
            "lavfi=[sofalizer=sofa=/usr/share/libmysofa/default.sofa:type=freq:radius=1]"
        );
        assert_eq!(
            with(phones(sofa, hrir), &only(&["headphone", "amovie", "aformat", "bs2b"])),
            "lavfi=[aformat=channel_layouts=stereo[s];amovie=/data/hrir.wav[h];[s][h]headphone=map=FL|FR:hrir=multich]",
            "no sofalizer: headphone with the HRIR file"
        );
        assert_eq!(
            with(phones(sofa, None), &only(&["headphone", "amovie", "aformat", "bs2b"])),
            "lavfi=[bs2b=profile=cmoy]"
        );
        assert_eq!(
            with(phones(Some("/home/a b/x.sofa"), None), &all),
            "lavfi=[bs2b=profile=cmoy]",
            "a path the graph cannot hold"
        );
        assert_eq!(with(phones(sofa, hrir), &only(&["crossfeed"])), "lavfi=[crossfeed]", "no bs2b: crossfeed");
        assert_eq!(
            with(phones(sofa, hrir), &only(&[])),
            "lavfi=[pan=stereo|c0=0.8*c0+0.2*c1|c1=0.8*c1+0.2*c0]",
            "nothing optional: a pan crossfeed, never silence"
        );
        assert_eq!(with(Spatial::Crossfeed, &all), "lavfi=[crossfeed]");
        assert_eq!(with(Spatial::Crossfeed, &only(&["bs2b"])), "lavfi=[bs2b]");
        assert_eq!(with(Spatial::Crossfeed, &only(&[])), "lavfi=[pan=stereo|c0=0.8*c0+0.2*c1|c1=0.8*c1+0.2*c0]");
        assert_eq!(with(Spatial::Speakers, &all), "lavfi=[surround=chl_out=5.1]");
        assert_eq!(
            with(Spatial::Speakers, &only(&[])),
            "lavfi=[pan=5.1|FL=c0|FR=c1|FC=0.5*c0+0.5*c1|LFE=0.5*c0+0.5*c1|BL=0.7*c0|BR=0.7*c1]"
        );
        let both = AudioEffects {
            spatial: Some(Spatial::Crossfeed),
            compressor: true,
            chorus: true,
            ..AudioEffects::default()
        };
        assert_eq!(
            audio_filters_with(&both, None, &all),
            "lavfi=[chorus=0.5:0.9:50|60:0.4|0.32:0.25|0.4:2|1.3,crossfeed,acompressor]",
            "spatial sound comes after the colouring effects, before the compressors"
        );
    }
}
