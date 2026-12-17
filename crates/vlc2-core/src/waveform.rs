//! Loudness overview of an audio file for the music seek bar.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::Result;
use crate::oneshot::{play_to_end, private_mpv};

/// Samples per second of the scratch decode; plenty for a few hundred bars.
const SAMPLE_RATE: usize = 4000;

/// Whether `url` can be drawn as a waveform: local files (paths, `file://`) and
/// generated sources (`av://`). A network stream is not decoded twice (and a live
/// one never ends), so it gets none (W-030).
pub fn has_waveform(url: &str) -> bool {
    crate::local_source(url, true)
}

/// Decodes the audio of `url` and returns `bars` peak levels from 0 to 1, the
/// loudest being 1. Blocks until the whole file is decoded (faster than real
/// time), so call it from a worker thread. Empty if the file has no audio.
pub fn waveform(url: &str, bars: usize) -> Result<Vec<f32>> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let scratch = Scratch(std::env::temp_dir().join(format!(
        "vlc2-waveform-{}-{}.raw",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )));
    decode(url, &scratch.0)?;
    let bytes = match std::fs::read(&scratch.0) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(err.into()),
    };
    Ok(peaks_from_pcm_le(&bytes, bars))
}

/// Deletes the scratch file when the decode is over, also on errors.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Writes the audio as mono 16-bit PCM through a private mpv instance.
fn decode(url: &str, raw: &std::path::Path) -> Result<()> {
    let mpv = private_mpv(|init| {
        init.set_property("vid", "no")?;
        init.set_property("sid", "no")?;
        init.set_property("ao", "pcm")?;
        init.set_property("ao-pcm-file", raw.to_string_lossy().as_ref())?;
        init.set_property("ao-pcm-waveheader", "no")?;
        init.set_property("audio-format", "s16")?;
        init.set_property("audio-channels", "mono")?;
        init.set_property("audio-samplerate", SAMPLE_RATE as i64)
    })?;
    play_to_end(&mpv, url)
}

/// Normalize the peaks in place. A partial final sample is not part of the signal.
fn peaks_from_pcm_le(bytes: &[u8], bars: usize) -> Vec<f32> {
    let samples = bytes.as_chunks::<2>().0;
    if samples.is_empty() || bars == 0 {
        return Vec::new();
    }
    let mut peaks = Vec::with_capacity(bars);
    let mut loudest = 0;
    for bar in 0..bars {
        let slice = &samples[bar * samples.len() / bars..(bar + 1) * samples.len() / bars];
        let peak = slice.iter().map(|&pair| i16::from_le_bytes(pair).unsigned_abs()).max().unwrap_or(0);
        loudest = loudest.max(peak);
        peaks.push(f32::from(peak));
    }
    if loudest == 0 {
        return Vec::new();
    }
    for peak in &mut peaks {
        *peak /= f32::from(loudest);
    }
    peaks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_local_and_generated_sources_get_a_waveform() {
        for url in ["/music/a.flac", "file:///music/a.flac", "av://lavfi:sine", "relative/a.mp3"] {
            assert!(has_waveform(url), "{url}");
        }
        for url in ["http://radio/x.mp3", "HTTPS://radio/x", "rtsp://cam", "ytdl://abc", ""] {
            assert!(!has_waveform(url), "{url}");
        }
    }

    #[test]
    fn peaks_follow_the_envelope() {
        let pcm = [100i16, 100, -20_000, -20_000].map(i16::to_le_bytes);
        assert_eq!(peaks_from_pcm_le(pcm.as_flattened(), 4), [0.005, 0.005, 1.0, 1.0]);
        assert!(peaks_from_pcm_le(&[0; 64], 4).is_empty());
        assert!(peaks_from_pcm_le(&[], 4).is_empty());
        assert!(peaks_from_pcm_le(&[1, 0], 0).is_empty());
    }

    #[test]
    fn pcm_peaks_keep_the_original_rounding_and_ignore_a_partial_sample() {
        assert_eq!(peaks_from_pcm_le(&[5, 0, 6, 0, 255], 2), [5.0 / 6.0, 1.0]);
        assert_eq!(peaks_from_pcm_le(&i16::MIN.to_le_bytes(), 3), [0.0, 0.0, 1.0]);
    }

    #[test]
    fn decodes_a_quiet_then_loud_tone() {
        let source = "av://lavfi:aevalsrc=if(lt(t\\,2)\\,0.1\\,0.8)*sin(2*PI*440*t):d=4";
        let bars = waveform(source, 8).unwrap();
        assert_eq!(bars.len(), 8);
        assert!(bars[..3].iter().all(|&level| (0.08..0.2).contains(&level)), "{bars:?}");
        assert!(bars[5..].iter().all(|&level| level > 0.9), "{bars:?}");
    }

    #[test]
    fn missing_file_has_no_waveform() {
        assert!(waveform("/nonexistent/song.flac", 8).unwrap().is_empty());
    }
}
