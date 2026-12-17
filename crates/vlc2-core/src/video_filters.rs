//! The video panel's filters (deinterlacing, flip, overlay text, noise reduction; D-070)
//! as one mpv `vf` chain.

use crate::has_filter;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VideoFilters {
    /// The deinterlacing filter of a chosen method; empty for mpv's own (see [`deinterlacing`]).
    pub deinterlacer: String,
    /// "hflip", "vflip" or empty.
    pub flip: String,
    marquee: String,
    denoise: String,
}

impl VideoFilters {
    /// Overlay text at `place` (Top, Center, Bottom) drawn with the font file `font`,
    /// and noise reduction from a slider 0..1; each only when libavfilter has it.
    pub fn set_extras(&mut self, text: &str, place: &str, denoise: f64, font: &str) {
        self.marquee = if has_filter("drawtext") { marquee_graph(text, place, font) } else { String::new() };
        self.denoise = if has_filter("hqdn3d") { denoise_graph(denoise) } else { String::new() };
    }

    fn active(&self) -> impl Iterator<Item = &str> {
        [&self.deinterlacer, &self.flip, &self.marquee, &self.denoise]
            .into_iter()
            .filter(|filter| !filter.is_empty())
            .map(String::as_str)
    }

    /// The `vf` value: deinterlacing first, so the flip sees whole frames, then overlay text and noise reduction.
    pub fn chain(&self) -> String {
        let mut chain = String::new();
        for filter in self.active() {
            if !chain.is_empty() {
                chain.push(',');
            }
            chain.push_str(filter);
        }
        chain
    }

    /// The `hwdec` value: filters need the frames in memory, so hardware decoding copies
    /// them back while any is on; otherwise the `configured` mode.
    pub fn hwdec<'a>(&self, configured: &'a str) -> &'a str {
        if self.active().next().is_none() { configured } else { "auto-copy" }
    }
}

/// mpv's `deinterlace` option and a `vf` filter for a mode (Automatic, On, Off) and method.
/// A chosen method replaces mpv's automatic filter; with mode Automatic it only touches
/// frames marked interlaced.
pub fn deinterlacing(mode: &str, method: &str) -> (&'static str, String) {
    if mode == "Off" {
        return ("no", String::new());
    }
    let deint = if mode == "On" { "all" } else { "interlaced" };
    let filter = match method {
        "Bwdif" => format!("lavfi-bwdif=mode=send_field:deint={deint}"),
        "Yadif" => format!("lavfi-yadif=mode=send_frame:deint={deint}"),
        "Yadif (2x)" => format!("lavfi-yadif=mode=send_field:deint={deint}"),
        _ => return (if mode == "On" { "yes" } else { "auto" }, String::new()),
    };
    ("no", filter)
}

/// `drawtext` for a short line. Empty when the text or the font path cannot sit in a lavfi graph.
fn marquee_graph(text: &str, place: &str, font: &str) -> String {
    let clean: String = text
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '.' | '!' | '?' | '-'))
        .take(80)
        .collect();
    let clean = clean.trim();
    if clean.is_empty() || font.is_empty() || font.chars().any(char::is_whitespace) {
        return String::new();
    }
    let y = match place {
        "Top" => "16",
        "Center" => "(h-th)/2",
        _ => "h-th-16",
    };
    format!("lavfi=[drawtext=fontfile='{font}':text='{clean}':fontsize=28:fontcolor=white:x=(w-tw)/2:y={y}]")
}

/// `hqdn3d` from a slider 0..1. Zero leaves the picture alone.
fn denoise_graph(amount: f64) -> String {
    if amount < 0.02 {
        return String::new();
    }
    let n = (amount * 4.0).clamp(0.1, 4.0);
    format!("lavfi=[hqdn3d={n:.2}:{n:.2}:{n:.2}:{n:.2}]")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_deinterlacing_method_replaces_mpvs_choice() {
        assert_eq!(deinterlacing("Automatic", "Automatic"), ("auto", String::new()));
        assert_eq!(deinterlacing("On", "Automatic"), ("yes", String::new()));
        assert_eq!(deinterlacing("Off", "Yadif"), ("no", String::new()));
        assert_eq!(deinterlacing("Automatic", "Yadif"), ("no", "lavfi-yadif=mode=send_frame:deint=interlaced".into()));
        assert_eq!(deinterlacing("On", "Yadif (2x)"), ("no", "lavfi-yadif=mode=send_field:deint=all".into()));
        assert_eq!(deinterlacing("On", "Bwdif").1, "lavfi-bwdif=mode=send_field:deint=all");
    }

    #[test]
    fn the_flip_follows_the_deinterlacer_and_copies_hardware_frames() {
        let mut filters = VideoFilters::default();
        assert_eq!((filters.chain().as_str(), filters.hwdec("vaapi")), ("", "vaapi"));
        filters.flip = "hflip".into();
        assert_eq!((filters.chain().as_str(), filters.hwdec("vaapi")), ("hflip", "auto-copy"));
        filters.deinterlacer = "lavfi-yadif=deint=all".into();
        filters.flip = "vflip".into();
        assert_eq!(filters.chain(), "lavfi-yadif=deint=all,vflip");
    }

    #[test]
    fn overlay_text_and_noise_reduction_join_the_chain() {
        assert_eq!(marquee_graph("", "Bottom", "/usr/share/fonts/Inter.ttf"), "");
        assert_eq!(marquee_graph("Hi", "Bottom", "/tmp/my font.ttf"), "");
        assert_eq!(
            marquee_graph("Hi: there", "Top", "/usr/share/fonts/Inter.ttf"),
            "lavfi=[drawtext=fontfile='/usr/share/fonts/Inter.ttf':text='Hi there':fontsize=28:fontcolor=white:x=(w-tw)/2:y=16]"
        );
        assert_eq!(denoise_graph(0.0), "");
        assert_eq!(denoise_graph(0.5), "lavfi=[hqdn3d=2.00:2.00:2.00:2.00]");
        let filters = VideoFilters {
            flip: "hflip".into(),
            marquee: marquee_graph("Hi", "Bottom", "/f.ttf"),
            denoise: denoise_graph(0.25),
            ..VideoFilters::default()
        };
        assert_eq!(
            filters.chain(),
            "hflip,lavfi=[drawtext=fontfile='/f.ttf':text='Hi':fontsize=28:fontcolor=white:x=(w-tw)/2:y=h-th-16],lavfi=[hqdn3d=1.00:1.00:1.00:1.00]"
        );
    }
}
