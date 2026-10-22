//! Loudness overview of an audio file for the music seek bar.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use libmpv2::Mpv;
use libmpv2::events::Event;

use crate::{Result, ensure_c_numeric_locale};

/// Samples per second of the scratch decode; plenty for a few hundred bars.
const SAMPLE_RATE: usize = 4000;

/// Whether `url` can be drawn as a waveform: local files (paths, `file://`) and
/// generated sources (`av://`). A network stream is not decoded twice (and a live
/// one never ends), so it gets none (W-030).
pub fn has_waveform(url: &str) -> bool {
    match url.split_once("://") {
        Some((scheme, _)) => matches!(scheme.to_ascii_lowercase().as_str(), "file" | "av"),
        None => !url.is_empty(),
    }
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
    let samples: Vec<i16> = match std::fs::read(&scratch.0) {
        Ok(bytes) => bytes.as_chunks::<2>().0.iter().map(|b| i16::from_le_bytes(*b)).collect(),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(err) => return Err(err.into()),
    };
    Ok(peaks(&samples, bars))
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
    ensure_c_numeric_locale();
    let mpv = Mpv::with_initializer(|init| {
        init.set_property("vid", "no")?;
        init.set_property("sid", "no")?;
        init.set_property("ao", "pcm")?;
        init.set_property("ao-pcm-file", raw.to_string_lossy().as_ref())?;
        init.set_property("ao-pcm-waveheader", "no")?;
        init.set_property("audio-format", "s16")?;
        init.set_property("audio-channels", "mono")?;
        init.set_property("audio-samplerate", SAMPLE_RATE as i64)?;
        init.set_property("msg-level", "all=no")?;
        Ok(())
    })?;
    mpv.command("loadfile", &[url, "replace"])?;
    loop {
        match mpv.wait_event(-1.0) {
            Some(Ok(Event::EndFile(_) | Event::Shutdown)) | Some(Err(_)) => return Ok(()),
            _ => {}
        }
    }
}

/// Peak of each of `bars` equal slices, relative to the loudest sample.
fn peaks(samples: &[i16], bars: usize) -> Vec<f32> {
    let loudest = samples.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
    if loudest == 0 || bars == 0 {
        return Vec::new();
    }
    (0..bars)
        .map(|bar| {
            let slice = &samples[bar * samples.len() / bars..(bar + 1) * samples.len() / bars];
            slice.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0) as f32 / loudest as f32
        })
        .collect()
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
        let samples: Vec<i16> = (0..400).map(|i| if i < 200 { 100 } else { -20_000 }).collect();
        assert_eq!(peaks(&samples, 4), [0.005, 0.005, 1.0, 1.0]);
        assert!(peaks(&[0; 64], 4).is_empty());
        assert!(peaks(&[], 4).is_empty());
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
