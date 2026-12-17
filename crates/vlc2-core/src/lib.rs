//! Playback engine: owns the libmpv instance, exposes typed commands and
//! forwards mpv state changes as [`PlayerEvent`]s from a dedicated thread.
//!
//! No Qt here. The UI layer passes [`Player::raw_handle`] to the video item and
//! receives events through the callback given to [`Player::new`].
//!
//! Commands never run on the caller's thread: with the render API a seek only
//! completes once the UI's render thread has drawn a frame, so a synchronous
//! mpv call from the UI thread would stall playback.

mod captures;
mod clip;
mod cues;
mod discs;
mod effects;
mod lavfi;
mod list;
mod logging;
mod oneshot;
mod pipewire;
mod player;
mod probe;
mod state;
mod stereo_test;
#[cfg(test)]
mod test_support;
mod thumbnail;
mod video_filters;
mod visualizer;
mod waveform;

pub use captures::{CaptureDevice, capture_devices, capture_open};
pub use clip::{can_clip, clip};
pub use cues::{Cue, has_cues, subtitle_cues};
pub use discs::{DiscDrive, DiscKind, disc_drives, disc_url};
pub use effects::{AudioEffects, Equalizer, Spatial, StereoMode, audio_filters, pitch_unavailable};
pub use lavfi::has_filter;
pub use logging::{LogDetails, LogFormat};
pub use player::{Player, PlayerConfig};
pub use probe::{Probe, Prober, Stream, probe};
pub use state::{AudioDevice, Chapter, Media, PlayerEvent, QueueEntry, Track};
pub use thumbnail::{frame, scrub_frame, thumbnail};
pub use video_filters::{VideoFilters, deinterlacing};
pub use visualizer::Visualizer;
pub use waveform::{has_waveform, waveform};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("mpv: {0}")]
    Mpv(#[from] libmpv2::Error),
    #[error("file: {0}")]
    Io(#[from] std::io::Error),
    /// An external tool (`ffmpeg`, `ffprobe`) failed, with its error output.
    #[error("{0}: {1}")]
    Tool(String, String),
    #[error("speaker test: {0}")]
    AudioTest(String),
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackKind {
    Video,
    Audio,
    Subtitle,
}

impl TrackKind {
    /// The kind of an mpv `track-list` entry from its `type`.
    fn from_mpv(kind: &str) -> Option<Self> {
        match kind {
            "video" => Some(Self::Video),
            "audio" => Some(Self::Audio),
            "sub" => Some(Self::Subtitle),
            _ => None,
        }
    }

    /// The kind's name in the UI: "video", "audio" or "subtitle".
    pub fn name(self) -> &'static str {
        match self {
            Self::Video => "video",
            Self::Audio => "audio",
            Self::Subtitle => "subtitle",
        }
    }

    /// The kind [`name`](Self::name) gives; anything else is a subtitle.
    pub fn from_name(name: &str) -> Self {
        match name {
            "video" => Self::Video,
            "audio" => Self::Audio,
            _ => Self::Subtitle,
        }
    }

    /// mpv property that selects the track of this kind.
    fn selector(self) -> &'static str {
        match self {
            Self::Video => "vid",
            Self::Audio => "aid",
            Self::Subtitle => "sid",
        }
    }
}

/// Locks `mutex`, also after a panic on another thread: the data stays usable.
fn lock<T>(mutex: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Whether `url` names a local file (a path or a `file://` URL) or, with `generated`, an `av://` source.
fn local_source(url: &str, generated: bool) -> bool {
    match url.split_once("://") {
        Some((scheme, _)) => scheme.eq_ignore_ascii_case("file") || (generated && scheme.eq_ignore_ascii_case("av")),
        None => !url.is_empty(),
    }
}

/// Runs an external tool and returns its output; a failure exit becomes [`Error::Tool`].
fn run_tool(command: &mut std::process::Command) -> Result<std::process::Output> {
    let output = command.output()?;
    if output.status.success() {
        return Ok(output);
    }
    let program = command.get_program().to_string_lossy().into_owned();
    Err(Error::Tool(program, String::from_utf8_lossy(&output.stderr).trim().to_owned()))
}

/// The JSON an external tool prints; `None` when it is missing or fails.
fn tool_json(command: &mut std::process::Command) -> Option<serde_json::Value> {
    serde_json::from_slice(&run_tool(command).ok()?.stdout).ok()
}

/// libmpv refuses to initialize unless `LC_NUMERIC` is "C". Qt sets the
/// process locale from the environment, so reset it before creating mpv.
fn ensure_c_numeric_locale() {
    // SAFETY: called on the UI thread before mpv starts; the argument is a valid C string.
    unsafe {
        libc::setlocale(libc::LC_NUMERIC, c"C".as_ptr());
    }
}
