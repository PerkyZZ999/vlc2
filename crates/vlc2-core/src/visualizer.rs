//! Visualizations of audio-only files, drawn by libavfilter.

use crate::has_filter;

/// "Visualizer" (D-052): VLC 3's visualizations redone with libavfilter, drawn
/// as the video of audio-only files through mpv's `lavfi-complex`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visualizer {
    /// VLC 3's spectrometer: a constant-Q analyser (notes, not bands).
    Spectrometer,
    /// VLC 3's scope: the oscilloscope line of the sound.
    Scope,
    /// VLC 3's spectrum: frequency bars on log scales.
    Spectrum,
    /// The two channels' waveforms, filled, one above the other.
    Waveform,
}

impl Visualizer {
    /// The visualizer named in Settings ("Spectometer" is Figma's spelling); `None` for any other name.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "Spectometer" | "Spectrometer" => Some(Self::Spectrometer),
            "Scope" => Some(Self::Scope),
            "Spectrum" => Some(Self::Spectrum),
            "Waveform" => Some(Self::Waveform),
            _ => None,
        }
    }

    /// The `lavfi-complex` graph at `width` x `height` pixels: the first audio
    /// track goes on to the speakers and, split off, becomes the video.
    /// `None` when the linked libavfilter can draw none of them.
    pub fn graph(self, width: u32, height: u32) -> Option<String> {
        self.graph_with(width, height, &has_filter)
    }

    /// [`Visualizer::graph`] with the filters `has` says the library provides: a
    /// missing analyser gives way to the next one, the oscilloscope last.
    fn graph_with(self, width: u32, height: u32, has: &dyn Fn(&str) -> bool) -> Option<String> {
        let size = format!("s={width}x{height}");
        let picture = |visualizer| match visualizer {
            Self::Spectrometer => ("showcqt", format!("showcqt={size}:r=30")),
            Self::Scope => ("showwaves", format!("showwaves={size}:mode=line:rate=30:colors=0xff8800")),
            Self::Spectrum => ("showfreqs", format!("showfreqs={size}:mode=bar:fscale=log:ascale=log:colors=0xff8800")),
            Self::Waveform => {
                ("showwaves", format!("showwaves={size}:mode=cline:split_channels=1:rate=30:colors=0xff8800|0xffb060"))
            }
        };
        if !has("asplit") || !has("format") {
            return None;
        }
        let order = [self, Self::Spectrum, Self::Spectrometer, Self::Scope];
        let (_, picture) = order.into_iter().map(picture).find(|(filter, _)| has(filter))?;
        Some(format!("[aid1]asplit[ao][a];[a]{picture},format=yuv420p[vo]"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::only;

    #[test]
    fn a_visualizer_gives_way_to_one_the_library_has() {
        let scope = "[aid1]asplit[ao][a];[a]showwaves=s=640x360:mode=line:rate=30:colors=0xff8800,format=yuv420p[vo]";
        let base = only(&["asplit", "format", "showwaves"]);
        assert_eq!(
            Visualizer::Spectrometer.graph_with(640, 360, &base).as_deref(),
            Some(scope),
            "no showcqt or showfreqs"
        );
        let freqs = only(&["asplit", "format", "showfreqs"]);
        assert!(Visualizer::Scope.graph_with(640, 360, &freqs).unwrap().contains("showfreqs="));
        assert_eq!(Visualizer::Scope.graph_with(640, 360, &only(&["asplit", "format"])), None, "nothing to draw with");
        assert_eq!(Visualizer::Scope.graph_with(640, 360, &only(&["showwaves"])), None, "no asplit");
    }

    #[test]
    fn each_visualizer_draws_the_first_audio_track() {
        assert_eq!(
            Visualizer::Scope.graph(640, 360).unwrap(),
            "[aid1]asplit[ao][a];[a]showwaves=s=640x360:mode=line:rate=30:colors=0xff8800,format=yuv420p[vo]"
        );
        for visualizer in [Visualizer::Spectrometer, Visualizer::Scope, Visualizer::Spectrum, Visualizer::Waveform] {
            let graph = visualizer.graph(1280, 720).unwrap();
            assert!(
                graph.starts_with("[aid1]asplit[ao][a];[a]") && graph.ends_with("[vo]") && graph.contains("s=1280x720"),
                "{graph}"
            );
        }
    }
}
