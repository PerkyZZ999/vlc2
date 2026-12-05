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
mod lavfi;
mod list;
mod oneshot;
mod pipewire;
mod probe;
mod stereo_test;
mod thumbnail;
mod waveform;

pub use lavfi::has_filter;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;

use libmpv2::events::{Event, PropertyData};
use libmpv2::{Format, Mpv};

pub use captures::{CaptureDevice, capture_devices, capture_open};
pub use clip::{can_clip, clip};
pub use cues::{Cue, has_cues, subtitle_cues};
pub use discs::{DiscDrive, DiscKind, disc_drives, disc_url};
pub use probe::{Probe, Stream, probe};
pub use thumbnail::{frame, scrub_frame, thumbnail};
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

/// Options applied when the mpv instance is created.
#[derive(Debug, Clone)]
pub struct PlayerConfig {
    /// `hwdec` option, e.g. `auto-safe` or `no`.
    pub hwdec: String,
    /// Audio output driver; `None` keeps mpv's default.
    pub audio_output: Option<String>,
    /// Video output: `libmpv` for the embedded render API, `null` for headless tests.
    pub video_output: String,
    /// mpv `msg-level` string, e.g. `all=warn`.
    pub log_level: String,
    /// Socket path for mpv's JSON IPC (`input-ipc-server`), for diagnostics.
    pub ipc_server: Option<String>,
}

impl Default for PlayerConfig {
    fn default() -> Self {
        Self {
            hwdec: "auto-safe".into(),
            audio_output: None,
            video_output: "libmpv".into(),
            log_level: "all=warn".into(),
            ipc_server: None,
        }
    }
}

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

    /// mpv property that selects the track of this kind.
    fn selector(self) -> &'static str {
        match self {
            Self::Video => "vid",
            Self::Audio => "aid",
            Self::Subtitle => "sid",
        }
    }
}

/// A video, audio or subtitle track of the current file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    /// mpv track id, unique per kind.
    pub id: i64,
    pub kind: TrackKind,
    /// Display name: the file name for external tracks, else the track title,
    /// the language, or "Track N".
    pub title: String,
    pub selected: bool,
    /// Shown together with the selected subtitle (`secondary-sid`). Never set for video or audio.
    pub secondary: bool,
    /// Loaded from a separate file (e.g. an `.srt`).
    pub external: bool,
    /// A still picture, such as the cover art of a music file.
    pub image: bool,
    /// The file holding the track: the separate file of an external track, otherwise `None` (the media itself).
    pub file: Option<String>,
    /// FFmpeg's index of the stream in its file (mpv `ff-index`).
    pub stream: Option<i64>,
}

/// What kind of file is playing, sent whenever the track list changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Media {
    /// mpv `path` of the file (path or URL).
    pub path: String,
    /// Audio without moving pictures: at most a cover image.
    pub music: bool,
    pub artist: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioDevice {
    /// mpv device name, e.g. `pipewire/alsa_output…`; `auto` picks the default.
    pub name: String,
    pub description: String,
    pub selected: bool,
}

/// One entry of the play queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueEntry {
    /// Path or URL as it was queued.
    pub path: String,
    /// The one that is playing (or about to).
    pub current: bool,
}

/// A chapter of the current file.
#[derive(Debug, Clone, PartialEq)]
pub struct Chapter {
    pub title: String,
    /// Where it starts, in seconds.
    pub time: f64,
}

/// State changes reported by mpv.
#[derive(Debug, Clone, PartialEq)]
pub enum PlayerEvent {
    TimePos(f64),
    Duration(f64),
    Paused(bool),
    Volume(f64),
    Muted(bool),
    Title(String),
    /// mpv is idle: nothing loaded.
    Idle(bool),
    /// The last file of the queue played to its end and stays on its last frame.
    Ended(bool),
    /// Size of the picture as shown (after aspect correction); zero without video.
    VideoSize {
        width: u32,
        height: u32,
    },
    /// The track list or the selection changed.
    Tracks(Vec<Track>),
    /// Follows every `Tracks` event while a file is loaded.
    Media(Media),
    /// The audio output devices or the selected one changed.
    AudioDevices(Vec<AudioDevice>),
    /// The play queue or the entry being played changed.
    Queue(Vec<QueueEntry>),
    Chapters(Vec<Chapter>),
    /// Index of the chapter being played; `None` before the first one or without chapters.
    Chapter(Option<usize>),
    FileLoaded,
    /// Playback stopped; `error` is set when the file could not be played.
    EndFile {
        error: Option<String>,
    },
    Shutdown,
}

/// What a change of an observed property is reported as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Watch {
    TimePos,
    Duration,
    Pause,
    Volume,
    Mute,
    Title,
    Idle,
    Ended,
    /// The track list, read again with the second subtitle.
    Tracks,
    AudioDevices,
    VideoSize,
    Chapters,
    Chapter,
    Queue,
}

/// Observed properties; each is observed with its index as reply id.
const OBSERVED: &[(&str, Format, Watch)] = &[
    ("time-pos", Format::Double, Watch::TimePos),
    ("duration", Format::Double, Watch::Duration),
    ("pause", Format::Flag, Watch::Pause),
    ("volume", Format::Double, Watch::Volume),
    ("mute", Format::Flag, Watch::Mute),
    ("media-title", Format::String, Watch::Title),
    ("idle-active", Format::Flag, Watch::Idle),
    ("track-list", Format::String, Watch::Tracks),
    ("audio-device-list", Format::String, Watch::AudioDevices),
    ("audio-device", Format::String, Watch::AudioDevices),
    ("playlist", Format::String, Watch::Queue),
    ("playlist-pos", Format::Int64, Watch::Queue),
    ("chapter-list", Format::String, Watch::Chapters),
    ("chapter", Format::Int64, Watch::Chapter),
    ("eof-reached", Format::Flag, Watch::Ended),
    ("dwidth", Format::Int64, Watch::VideoSize),
    ("dheight", Format::Int64, Watch::VideoSize),
    ("secondary-sid", Format::Int64, Watch::Tracks),
];

enum Command {
    /// `loadfile`: `options` (`name=value,...`) hold for this file only; `append` queues it
    /// instead of replacing what plays.
    Load {
        url: String,
        options: String,
        append: bool,
    },
    PlayQueued(usize),
    RemoveQueued(usize),
    MoveQueued(usize, usize),
    ShuffleQueue(bool),
    Next,
    Previous,
    Stop,
    SetPaused(bool),
    TogglePause,
    SeekTo(f64),
    SeekBy(f64),
    SetOption(String, String),
    /// `lavfi-complex` for the playing file: mpv applies a changed graph only when a
    /// file starts, so the current entry restarts where it was (D-052).
    SetGraph(String, f64),
    FrameStep(bool),
    SetChapter(usize),
    CycleTrack(TrackKind),
    SetVolume(f64),
    SetMuted(bool),
    SelectTrack(TrackKind, Option<i64>),
    /// A second subtitle, shown with the selected one. `None` clears it.
    SecondarySubtitle(Option<i64>),
    AddSubtitle(String),
    AddAudio(String),
    SetAudioDevice(String),
    CropTo(Option<f64>),
    ShowText(String, u64),
    /// Append mpv's log lines as JSON at this path; empty turns that off.
    SetLog(String, LogFormat, LogDetails),
    /// Show or hide mpv's statistics overlay.
    ShowStatistics(bool),
    TestStereo(Sender<Result<()>>),
    Quit,
}

/// The aspect ratio the picture is cropped to, kept for the files that follow.
type Crop = Arc<std::sync::Mutex<Option<f64>>>;

pub struct Player {
    mpv: Arc<Mpv>,
    commands: Sender<Command>,
    threads: Vec<JoinHandle<()>>,
}

impl Player {
    /// Creates the mpv instance and starts the event and command threads.
    /// `on_event` runs on the event thread, so it must hand events over to the
    /// UI thread itself.
    pub fn new(config: &PlayerConfig, on_event: impl Fn(PlayerEvent) + Send + 'static) -> Result<Self> {
        ensure_c_numeric_locale();
        let pipewire = pipewire::running();
        let mpv = Mpv::with_initializer(|init| {
            init.set_property("vo", config.video_output.as_str())?;
            init.set_property("hwdec", config.hwdec.as_str())?;
            init.set_property("msg-level", config.log_level.as_str())?;
            init.set_property("terminal", "yes")?;
            init.set_property("idle", "yes")?;
            init.set_property("keep-open", "yes")?;
            // The name the desktop's volume mixer shows for the app's sound.
            init.set_property("audio-client-name", "VLC")?;
            // Seeks are exact unless `set_option("hr-seek", "no")` asks for keyframes.
            init.set_property("hr-seek", "yes")?;
            if let Some(ao) = &config.audio_output {
                init.set_property("ao", ao.as_str())?;
            } else if !pipewire {
                init.set_property("ao", "pulse,alsa,jack")?;
            }
            if let Some(path) = &config.ipc_server {
                init.set_property("input-ipc-server", path.as_str())?;
            }
            Ok(())
        })?;
        // Listing devices makes mpv probe every audio output, PipeWire's included, whatever
        // `ao` says (D-060). A fixed output has none to choose from anyway.
        let list_devices = config.audio_output.is_none() && pipewire;
        if !pipewire {
            tracing::info!("no PipeWire server: playing through PulseAudio or ALSA, without a device list");
        }
        for (id, (name, format, watch)) in (0u64..).zip(OBSERVED) {
            if list_devices || *watch != Watch::AudioDevices {
                mpv.observe_property(name, *format, id)?;
            }
        }
        let mpv = Arc::new(mpv);
        let (commands, queue) = mpsc::channel();
        let crop = Crop::default();
        let json_log = Arc::new(LogSink::default());
        let spawn = |name: &str, run: Box<dyn FnOnce() + Send>| {
            std::thread::Builder::new().name(name.into()).spawn(run).expect("spawn mpv thread")
        };
        let threads = vec![
            spawn("mpv-events", {
                let (mpv, crop, json_log) = (Arc::clone(&mpv), Arc::clone(&crop), Arc::clone(&json_log));
                Box::new(move || event_loop(&mpv, &on_event, &crop, &json_log))
            }),
            spawn("mpv-commands", {
                let (mpv, json_log) = (Arc::clone(&mpv), Arc::clone(&json_log));
                Box::new(move || command_loop(&mpv, &queue, &crop, &json_log))
            }),
        ];
        Ok(Self { mpv, commands, threads })
    }

    /// Raw `mpv_handle*` for the render API (vlc2-video). Valid while `self` lives.
    pub fn raw_handle(&self) -> *mut libc::c_void {
        self.mpv.ctx.as_ptr().cast()
    }

    pub fn open(&self, url: &str) {
        self.open_with(url, "");
    }

    /// Opens `url` with mpv `options` (`name=value,...`) that hold for this file only.
    pub fn open_with(&self, url: &str, options: &str) {
        self.send(Command::Load { url: url.to_owned(), options: options.to_owned(), append: false });
    }

    /// Adds a file to the end of the play queue; starts it if nothing is playing.
    pub fn enqueue(&self, url: &str) {
        self.enqueue_with(url, "");
    }

    /// Adds a file to the end of the play queue with mpv `options` for it alone.
    pub fn enqueue_with(&self, url: &str, options: &str) {
        self.send(Command::Load { url: url.to_owned(), options: options.to_owned(), append: true });
    }

    /// Jumps to the queue entry at `index`.
    pub fn play_queued(&self, index: usize) {
        self.send(Command::PlayQueued(index));
    }

    /// Takes the entry at `index` out of the queue; removing the playing one moves on to the next.
    pub fn remove_queued(&self, index: usize) {
        self.send(Command::RemoveQueued(index));
    }

    /// Moves the entry at `from` so that it ends up at `to`.
    pub fn move_queued(&self, from: usize, to: usize) {
        self.send(Command::MoveQueued(from, to));
    }

    /// Puts the queue in a random order, or back in the order it had before.
    pub fn shuffle_queue(&self, shuffled: bool) {
        self.send(Command::ShuffleQueue(shuffled));
    }

    /// Plays the next / previous queue entry; does nothing at either end.
    pub fn next(&self) {
        self.send(Command::Next);
    }

    pub fn previous(&self) {
        self.send(Command::Previous);
    }

    pub fn stop(&self) {
        self.send(Command::Stop);
    }

    pub fn set_paused(&self, paused: bool) {
        self.send(Command::SetPaused(paused));
    }

    pub fn toggle_pause(&self) {
        self.send(Command::TogglePause);
    }

    /// Sets an mpv option or property by name (`sub-delay`, `hue`, …), as a preference would.
    /// mpv parses the text itself; a name or value it rejects is logged and ignored.
    pub fn set_option(&self, name: &str, value: &str) {
        self.send(Command::SetOption(name.to_owned(), value.to_owned()));
    }

    /// Sets `lavfi-complex` (a visualizer graph, or "" for none) and restarts the
    /// playing file at `at` seconds so the graph takes effect.
    pub fn set_graph(&self, graph: &str, at: f64) {
        self.send(Command::SetGraph(graph.to_owned(), at));
    }

    /// Shows or hides mpv's statistics overlay (its built-in `stats` script) over the picture.
    pub fn show_statistics(&self, on: bool) {
        self.send(Command::ShowStatistics(on));
    }

    /// Writes mpv's log as JSON lines at `path`. An empty path leaves the plain `log-file` option in charge.
    pub fn set_log(&self, path: &str, format: LogFormat, details: LogDetails) {
        self.send(Command::SetLog(path.to_owned(), format, details));
    }

    /// Seeks to an absolute position in seconds.
    pub fn seek_to(&self, seconds: f64) {
        self.send(Command::SeekTo(seconds));
    }

    /// Seeks relative to the current position, in seconds.
    pub fn seek_by(&self, seconds: f64) {
        self.send(Command::SeekBy(seconds));
    }

    /// Volume in percent (100 = unity gain).
    pub fn set_volume(&self, percent: f64) {
        self.send(Command::SetVolume(percent));
    }

    pub fn set_muted(&self, muted: bool) {
        self.send(Command::SetMuted(muted));
    }

    /// Jumps to the start of a chapter.
    pub fn set_chapter(&self, index: usize) {
        self.send(Command::SetChapter(index));
    }

    /// Pauses and shows the next or the previous frame.
    pub fn frame_step(&self, forward: bool) {
        self.send(Command::FrameStep(forward));
    }

    /// Switches to the next track of the given kind, with "off" after the last one.
    pub fn cycle_track(&self, kind: TrackKind) {
        self.send(Command::CycleTrack(kind));
    }

    /// Switches to a track of the given kind; `None` turns that kind off.
    pub fn select_track(&self, kind: TrackKind, id: Option<i64>) {
        self.send(Command::SelectTrack(kind, id));
    }

    /// Shows `id` as the second subtitle, or clears it. The selected subtitle stays.
    pub fn select_secondary_subtitle(&self, id: Option<i64>) {
        self.send(Command::SecondarySubtitle(id));
    }

    /// Loads a subtitle file and selects it.
    pub fn add_subtitle(&self, path: &str) {
        self.send(Command::AddSubtitle(path.to_owned()));
    }

    /// Adds an audio file to the tracks of what is playing, without switching to it.
    pub fn add_audio(&self, path: &str) {
        self.send(Command::AddAudio(path.to_owned()));
    }

    pub fn set_audio_device(&self, name: &str) {
        self.send(Command::SetAudioDevice(name.to_owned()));
    }

    /// Crops the centre of the picture to `aspect` (width / height as shown), for this
    /// file and the next ones; `None` shows the whole picture again.
    pub fn crop_to(&self, aspect: Option<f64>) {
        self.send(Command::CropTo(aspect));
    }

    /// Shows `text` over the picture for `duration` (mpv's on-screen display). The text is
    /// shown as it is: `${…}` is not expanded.
    pub fn show_text(&self, text: &str, duration: std::time::Duration) {
        self.send(Command::ShowText(text.to_owned(), u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)));
    }

    /// mpv's and FFmpeg's versions, as mpv reports them.
    pub fn versions(&self) -> (String, String) {
        let version = |name| self.mpv.get_property::<String>(name).unwrap_or_default();
        (version("mpv-version"), version("ffmpeg-version"))
    }

    /// Plays a quiet left-then-right tone through a snapshot of the current output,
    /// volume, mute and filters. The receiver reports completion or an output error.
    /// Playback and its queue are untouched; an overlapping test is refused.
    pub fn test_stereo(&self) -> Receiver<Result<()>> {
        let (reply, finished) = mpsc::channel();
        self.send(Command::TestStereo(reply));
        finished
    }

    fn send(&self, command: Command) {
        // The receiver lives until `drop` joins the command thread.
        let _ = self.commands.send(command);
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        // `quit` makes mpv emit Shutdown, which ends the event thread.
        self.send(Command::Quit);
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

fn command_loop(mpv: &Mpv, queue: &Receiver<Command>, crop: &Crop, json_log: &Log) {
    let mut audio_test = None;
    // The stats script only offers a toggle, so remember what it shows.
    let mut statistics = false;
    for command in queue {
        let quit = matches!(command, Command::Quit);
        let result = match command {
            Command::Load { url, options, append } => {
                // Opening a file is asking to watch it, even after a pause or the end of the last one.
                let unpause = if append { Ok(()) } else { mpv.set_property("pause", false) };
                let mode = if append { "append-play" } else { "replace" };
                unpause.and_then(|()| mpv.command("loadfile", &[&url, mode, "-1", &options]))
            }
            Command::PlayQueued(index) => mpv.set_property("playlist-pos", index as i64),
            Command::RemoveQueued(index) => mpv.command("playlist-remove", &[&index.to_string()]),
            // mpv inserts before the target index, counted before the entry is taken out.
            Command::MoveQueued(from, to) => {
                mpv.command("playlist-move", &[&from.to_string(), &(if to > from { to + 1 } else { to }).to_string()])
            }
            Command::ShuffleQueue(true) => mpv.command("playlist-shuffle", &[]),
            Command::ShuffleQueue(false) => mpv.command("playlist-unshuffle", &[]),
            Command::Next => mpv.command("playlist-next", &["weak"]),
            Command::Previous => mpv.command("playlist-prev", &["weak"]),
            Command::Stop => mpv.command("stop", &[]),
            Command::SetPaused(paused) => mpv.set_property("pause", paused),
            Command::TogglePause => mpv.command("cycle", &["pause"]),
            Command::SeekTo(seconds) => mpv.command("seek", &[&seconds.to_string(), "absolute"]),
            Command::SeekBy(seconds) => mpv.command("seek", &[&seconds.to_string(), "relative"]),
            Command::SetOption(name, value) => mpv.set_property(&name, value),
            Command::SetGraph(graph, at) => {
                // `start` is put back to "none" once the file has loaded again.
                mpv.set_property("lavfi-complex", graph.as_str())
                    .and_then(|()| mpv.set_property("start", format!("{at:.3}").as_str()))
                    .and_then(|()| mpv.command("playlist-play-index", &["current"]))
            }
            Command::SetChapter(index) => mpv.set_property("chapter", index as i64),
            Command::FrameStep(true) => mpv.command("frame-step", &[]),
            Command::FrameStep(false) => mpv.command("frame-back-step", &[]),
            Command::CycleTrack(kind) => mpv.command("cycle", &[kind.selector()]),
            Command::SetVolume(percent) => mpv.set_property("volume", percent),
            Command::SetMuted(muted) => mpv.set_property("mute", muted),
            Command::SelectTrack(kind, id) => {
                mpv.set_property(kind.selector(), id.map_or_else(|| "no".to_owned(), |id| id.to_string()))
            }
            Command::SecondarySubtitle(id) => {
                let current = mpv.get_property::<i64>("secondary-sid").ok();
                let primary = mpv.get_property::<i64>("sid").ok();
                // Choosing it again, or the subtitle already showing, clears the second one.
                let value = match id {
                    Some(id) if current == Some(id) || primary == Some(id) => "no".to_owned(),
                    Some(id) => id.to_string(),
                    None => "no".to_owned(),
                };
                mpv.set_property("secondary-sid", value.as_str())
            }
            Command::AddAudio(path) => match loaded_track(mpv, &path) {
                Some(_) => Ok(()),
                None => mpv.command("audio-add", &[&path, "auto"]),
            },
            Command::AddSubtitle(path) => match loaded_track(mpv, &path) {
                Some(id) => mpv.set_property("sid", id),
                None => mpv.command("sub-add", &[&path, "select"]),
            },
            Command::SetAudioDevice(name) => mpv.set_property("audio-device", name),
            Command::CropTo(aspect) => {
                *lock(crop) = aspect;
                match aspect {
                    Some(aspect) => apply_crop(mpv, aspect),
                    None => mpv.set_property("video-crop", ""),
                }
            }
            Command::ShowText(text, milliseconds) => mpv.command("show-text", &[&text, &milliseconds.to_string()]),
            Command::SetLog(path, format, details) => json_log.set(mpv, &path, format, details),
            Command::ShowStatistics(on) if on == statistics => Ok(()),
            Command::ShowStatistics(on) => {
                statistics = on;
                mpv.command("script-binding", &["stats/display-stats-toggle"])
            }
            Command::TestStereo(reply) => {
                stereo_test::start(mpv, &mut audio_test, reply);
                Ok(())
            }
            Command::Quit => mpv.command("quit", &[]),
        };
        if let Err(err) = result {
            tracing::warn!("mpv command failed: {err}");
        }
        if quit {
            break;
        }
    }
    if let Some(thread) = audio_test
        && thread.join().is_err()
    {
        tracing::warn!("speaker test worker panicked");
    }
}

/// Sets `video-crop` to the centre of the current picture with the shown `aspect`.
fn apply_crop(mpv: &Mpv, aspect: f64) -> libmpv2::Result<()> {
    let (Ok(width), Ok(height)) =
        (mpv.get_property::<i64>("video-params/w"), mpv.get_property::<i64>("video-params/h"))
    else {
        return Ok(());
    };
    let par = mpv.get_property::<f64>("video-params/par").unwrap_or(1.0);
    let crop =
        crop_size(width as f64, height as f64, par, aspect).map_or_else(String::new, |(w, h)| format!("{w}x{h}"));
    if mpv.get_property::<String>("video-crop").unwrap_or_default() != crop {
        mpv.set_property("video-crop", crop)?;
    }
    Ok(())
}

/// Pixels of a `width` x `height` picture (pixel aspect `par`) to keep so that it shows with
/// `aspect`, centred; `None` when it already does.
fn crop_size(width: f64, height: f64, par: f64, aspect: f64) -> Option<(u32, u32)> {
    let shown = width * par / height;
    if width <= 0.0 || height <= 0.0 || aspect <= 0.0 || (shown - aspect).abs() < 0.005 {
        return None;
    }
    Some(if shown > aspect {
        ((aspect * height / par).round() as u32, height as u32)
    } else {
        (width as u32, (width * par / aspect).round() as u32)
    })
}

fn event_loop(mpv: &Mpv, on_event: &dyn Fn(PlayerEvent), crop: &Crop, json_log: &Log) {
    let mut position = Position::default();
    loop {
        let Some(event) = mpv.wait_event(-1.0) else {
            continue;
        };
        let event = match event {
            Ok(Event::Shutdown) => {
                on_event(PlayerEvent::Shutdown);
                return;
            }
            Ok(Event::FileLoaded) => {
                // Only `set_graph` sets `start`, for its restart (D-052).
                let _ = mpv.set_property("start", "none");
                Some(PlayerEvent::FileLoaded)
            }
            Ok(Event::EndFile(_)) => Some(PlayerEvent::EndFile { error: None }),
            // libmpv2 reports an end-file with an error code as `Err(Raw(code))`.
            Err(libmpv2::Error::Raw(code)) if let Some(message) = playback_error(code) => {
                Some(PlayerEvent::EndFile { error: Some(message.to_owned()) })
            }
            Ok(Event::PropertyChange { change, reply_userdata, .. }) => {
                let watch = usize::try_from(reply_userdata).ok().and_then(|id| OBSERVED.get(id)).map(|(_, _, w)| *w);
                watch.and_then(|watch| watch_event(mpv, watch, change, crop, &mut position, on_event))
            }
            Ok(Event::LogMessage { prefix, level, text, .. }) => {
                json_log.write(prefix, level, text);
                None
            }
            Ok(_) => None,
            Err(err) => {
                tracing::warn!("mpv event error: {err}");
                None
            }
        };
        if let Some(event) = event {
            on_event(event);
        }
    }
}

/// The message for an mpv error that ends a file, or `None` when it is not a playback error.
fn playback_error(code: libmpv2::MpvError) -> Option<&'static str> {
    use libmpv2::mpv_error as e;
    [
        (e::LoadingFailed, "The file could not be opened"),
        (e::UnknownFormat, "Unrecognized file format"),
        (e::NothingToPlay, "No audio or video to play"),
        (e::Unsupported, "Unsupported media"),
        (e::VoInitFailed, "Video output failed to start"),
        (e::AoInitFailed, "Audio output failed to start"),
    ]
    .into_iter()
    .find_map(|(c, message)| (c == code).then_some(message))
}

/// Thins out the playing position: mpv reports it every frame, the UI needs about
/// 20 updates a second. Jumps (seeks) and changes while paused (frame steps) pass.
#[derive(Default)]
struct Position {
    paused: bool,
    last: Option<(std::time::Instant, f64)>,
}

impl Position {
    const INTERVAL: std::time::Duration = std::time::Duration::from_millis(50);

    fn passes(&mut self, event: &PlayerEvent, now: std::time::Instant) -> bool {
        match *event {
            PlayerEvent::Paused(paused) => self.paused = paused,
            PlayerEvent::TimePos(seconds) => {
                let due = self.last.is_none_or(|(at, shown)| {
                    self.paused || now.duration_since(at) >= Self::INTERVAL || (seconds - shown).abs() > 0.5
                });
                if !due {
                    return false;
                }
                self.last = Some((now, seconds));
            }
            _ => {}
        }
        true
    }
}

/// The event for a change of an observed property, if any.
fn watch_event(
    mpv: &Mpv,
    watch: Watch,
    change: PropertyData<'_>,
    crop: &Crop,
    position: &mut Position,
    on_event: &dyn Fn(PlayerEvent),
) -> Option<PlayerEvent> {
    let event = match (watch, change) {
        (Watch::TimePos, PropertyData::Double(v)) => PlayerEvent::TimePos(v),
        (Watch::Duration, PropertyData::Double(v)) => PlayerEvent::Duration(v),
        (Watch::Pause, PropertyData::Flag(v)) => PlayerEvent::Paused(v),
        (Watch::Volume, PropertyData::Double(v)) => PlayerEvent::Volume(v),
        (Watch::Mute, PropertyData::Flag(v)) => PlayerEvent::Muted(v),
        (Watch::Title, PropertyData::Str(v)) => PlayerEvent::Title(v.to_owned()),
        (Watch::Idle, PropertyData::Flag(v)) => PlayerEvent::Idle(v),
        (Watch::Ended, PropertyData::Flag(v)) => PlayerEvent::Ended(v),
        (Watch::Tracks, _) => {
            let tracks = read_tracks(mpv);
            let media = read_media(mpv, &tracks);
            on_event(PlayerEvent::Tracks(tracks));
            return media.map(PlayerEvent::Media);
        }
        (Watch::AudioDevices, _) => PlayerEvent::AudioDevices(read_audio_devices(mpv)),
        (Watch::VideoSize, _) => {
            // A new picture (another file) is cropped like the last one.
            if let Some(aspect) = *lock(crop)
                && let Err(err) = apply_crop(mpv, aspect)
            {
                tracing::warn!("cannot crop: {err}");
            }
            let size = |name| mpv.get_property::<i64>(name).ok().and_then(|v| u32::try_from(v).ok()).unwrap_or(0);
            PlayerEvent::VideoSize { width: size("dwidth"), height: size("dheight") }
        }
        (Watch::Chapters, _) => PlayerEvent::Chapters(read_chapters(mpv)),
        (Watch::Chapter, _) => {
            PlayerEvent::Chapter(mpv.get_property::<i64>("chapter").ok().and_then(|index| usize::try_from(index).ok()))
        }
        (Watch::Queue, _) => PlayerEvent::Queue(read_queue(mpv)),
        // A property that is unavailable (no file) reports no value.
        _ => return None,
    };
    Some(event).filter(|event| position.passes(event, std::time::Instant::now()))
}

fn read_tracks(mpv: &Mpv) -> Vec<Track> {
    let secondary = mpv.get_property::<i64>("secondary-sid").ok();
    list::read(mpv, "track-list", |track| {
        let kind = TrackKind::from_mpv(&track.text("type")?)?;
        let id = track.int("id")?;
        let external = track.flag("external");
        let file = track.text("external-filename").filter(|_| external);
        let file_name = file.as_deref().map(|path| base_name(path).to_owned());
        let title = file_name
            .or_else(|| track.text("title"))
            .or_else(|| track.text("lang").map(|code| language_name(&code).to_owned()))
            .unwrap_or_else(|| format!("Track {id}"));
        Some(Track {
            id,
            kind,
            title,
            selected: track.flag("selected"),
            secondary: kind == TrackKind::Subtitle && secondary == Some(id),
            external,
            image: track.flag("image") || track.flag("albumart"),
            file,
            stream: track.int("ff-index"),
        })
    })
}

/// Track id of the file `path` if it is loaded already (mpv finds subtitle files
/// named like the video by itself); adding it again would list it twice.
fn loaded_track(mpv: &Mpv, path: &str) -> Option<i64> {
    list::read(mpv, "track-list", |track| {
        track.int("id").filter(|_| track.text("external-filename").as_deref() == Some(path))
    })
    .into_iter()
    .next()
}

fn read_queue(mpv: &Mpv) -> Vec<QueueEntry> {
    let current = mpv.get_property::<i64>("playlist-pos").unwrap_or(-1);
    list::read(mpv, "playlist", |entry| {
        Some(QueueEntry { path: entry.text("filename")?, current: entry.index == current })
    })
}

fn read_chapters(mpv: &Mpv) -> Vec<Chapter> {
    list::read(mpv, "chapter-list", |chapter| {
        Some(Chapter { time: chapter.float("time")?, title: chapter.text("title").unwrap_or_default() })
    })
}

fn read_media(mpv: &Mpv, tracks: &[Track]) -> Option<Media> {
    let path = mpv.get_property::<String>("path").ok()?;
    let has_audio = tracks.iter().any(|t| t.kind == TrackKind::Audio);
    let has_video = tracks.iter().any(|t| t.kind == TrackKind::Video && !t.image);
    let artist = mpv.get_property::<String>("metadata/by-key/artist").ok().filter(|artist| !artist.is_empty());
    Some(Media { path, music: has_audio && !has_video, artist })
}

fn read_audio_devices(mpv: &Mpv) -> Vec<AudioDevice> {
    let current = mpv.get_property::<String>("audio-device").unwrap_or_default();
    list::read(mpv, "audio-device-list", |device| {
        let name = device.text("name")?;
        Some(AudioDevice {
            description: device.text("description").unwrap_or_else(|| name.clone()),
            selected: name == current,
            name,
        })
    })
}

fn base_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// English name for an ISO 639 language code; unknown codes are returned as they are.
fn language_name(code: &str) -> &str {
    const NAMES: &[(&[&str], &str)] = &[
        (&["en", "eng"], "English"),
        (&["fr", "fre", "fra"], "French"),
        (&["de", "ger", "deu"], "German"),
        (&["es", "spa"], "Spanish"),
        (&["it", "ita"], "Italian"),
        (&["pt", "por"], "Portuguese"),
        (&["nl", "dut", "nld"], "Dutch"),
        (&["sv", "swe"], "Swedish"),
        (&["no", "nor", "nob"], "Norwegian"),
        (&["da", "dan"], "Danish"),
        (&["fi", "fin"], "Finnish"),
        (&["pl", "pol"], "Polish"),
        (&["cs", "cze", "ces"], "Czech"),
        (&["hu", "hun"], "Hungarian"),
        (&["ro", "rum", "ron"], "Romanian"),
        (&["el", "gre", "ell"], "Greek"),
        (&["tr", "tur"], "Turkish"),
        (&["ru", "rus"], "Russian"),
        (&["uk", "ukr"], "Ukrainian"),
        (&["ar", "ara"], "Arabic"),
        (&["he", "heb"], "Hebrew"),
        (&["hi", "hin"], "Hindi"),
        (&["th", "tha"], "Thai"),
        (&["vi", "vie"], "Vietnamese"),
        (&["id", "ind"], "Indonesian"),
        (&["ja", "jpn"], "Japanese"),
        (&["ko", "kor"], "Korean"),
        (&["zh", "chi", "zho"], "Chinese"),
    ];
    let lower = code.to_ascii_lowercase();
    NAMES.iter().find(|(codes, _)| codes.contains(&lower.as_str())).map_or(code, |(_, name)| name)
}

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
fn audio_filters_with(effects: &AudioEffects, equalizer: Option<&Equalizer>, has: &dyn Fn(&str) -> bool) -> String {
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

/// How the log file is written ("Log format").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    /// `[level][prefix] text`, like mpv's own log.
    Plain,
    /// One JSON object per line.
    Json,
}

/// How much of mpv's messages the log keeps ("Log details").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogDetails {
    Errors,
    Warnings,
    Everything,
}

impl LogDetails {
    fn level(self) -> &'static std::ffi::CStr {
        match self {
            Self::Errors => c"error",
            Self::Warnings => c"warn",
            Self::Everything => c"debug",
        }
    }
}

impl LogFormat {
    /// One mpv log message as a line of this format.
    fn line(self, prefix: &str, level: &str, text: &str) -> String {
        let text = text.trim_end_matches(['\r', '\n']);
        match self {
            Self::Plain => format!("[{level}][{prefix}] {text}\n"),
            Self::Json => format!("{}\n", serde_json::json!({ "prefix": prefix, "level": level, "text": text })),
        }
    }
}

/// The open log, set from the command thread and written from the event thread.
#[derive(Default)]
struct LogSink(std::sync::Mutex<Option<(std::fs::File, LogFormat)>>);

type Log = Arc<LogSink>;

impl LogSink {
    fn write(&self, prefix: &str, level: &str, text: &str) {
        if let Some((file, format)) = lock(&self.0).as_mut() {
            let _ = std::io::Write::write_all(file, format.line(prefix, level, text).as_bytes());
        }
    }

    /// `path` empty stops the log. Otherwise later messages up to `details` are appended there,
    /// whatever `msg-level` the terminal uses.
    fn set(&self, mpv: &Mpv, path: &str, format: LogFormat, details: LogDetails) -> libmpv2::Result<()> {
        let mut slot = lock(&self.0);
        *slot = None;
        request_log_messages(mpv, c"no");
        if path.is_empty() {
            return Ok(());
        }
        match std::fs::OpenOptions::new().create(true).append(true).open(path) {
            Ok(file) => {
                *slot = Some((file, format));
                request_log_messages(mpv, details.level());
            }
            Err(err) => tracing::warn!("log {path}: {err}"),
        }
        Ok(())
    }
}

/// Locks `mutex`, also after a panic on another thread: the data stays usable.
fn lock<T>(mutex: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn request_log_messages(mpv: &Mpv, level: &std::ffi::CStr) {
    // SAFETY: `level` is a nul-terminated string, and this may run beside `wait_event` on the other thread.
    unsafe {
        libmpv2_sys::mpv_request_log_messages(mpv.ctx.as_ptr(), level.as_ptr());
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crossbeam_channel::unbounded;
    use std::time::{Duration, Instant};

    fn headless() -> PlayerConfig {
        PlayerConfig {
            hwdec: "no".into(),
            audio_output: Some("null".into()),
            video_output: "null".into(),
            log_level: "all=no".into(),
            ipc_server: None,
        }
    }

    #[test]
    fn a_fixed_output_lists_no_devices() {
        let (tx, rx) = unbounded();
        let player = Player::new(&headless(), move |ev| {
            let _ = tx.send(ev);
        })
        .unwrap();
        player.open("av://lavfi:sine=duration=30");
        let deadline = Instant::now() + Duration::from_secs(3);
        let events: Vec<_> =
            std::iter::from_fn(|| rx.recv_timeout(deadline.checked_duration_since(Instant::now())?).ok()).collect();
        assert!(events.contains(&PlayerEvent::FileLoaded), "{events:?}");
        assert!(!events.iter().any(|e| matches!(e, PlayerEvent::AudioDevices(_))), "{events:?}");
    }

    fn wait_for(rx: &crossbeam_channel::Receiver<PlayerEvent>, pred: impl Fn(&PlayerEvent) -> bool) -> bool {
        let deadline = Instant::now() + Duration::from_secs(10);
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            match rx.recv_timeout(left) {
                Ok(ev) if pred(&ev) => return true,
                Ok(_) => {}
                Err(_) => return false,
            }
        }
        false
    }

    #[test]
    fn plays_lavfi_source_and_reports_time() {
        let (tx, rx) = unbounded();
        let player = Player::new(&headless(), move |ev| {
            let _ = tx.send(ev);
        })
        .unwrap();
        player.open("av://lavfi:sine=frequency=440:duration=3");
        assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
        assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::Duration(d) if (*d - 3.0).abs() < 0.1)));
        assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::TimePos(t) if *t > 0.2)));
    }

    #[test]
    fn statistics_show_and_hide_once_each() {
        let player = Player::new(&headless(), |_| {}).unwrap();
        // While the overlay is up, the stats script holds its page keys in a forced section.
        let shown = || {
            let bindings = player.mpv.get_property::<String>("input-bindings").unwrap_or_default();
            bindings.contains("input_forced_stats")
        };
        let settle = |want: bool| {
            let deadline = Instant::now() + Duration::from_secs(5);
            while shown() != want && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(50));
            }
            shown() == want
        };
        assert!(!shown());
        player.show_statistics(true);
        player.show_statistics(true);
        assert!(settle(true), "on shows the overlay, and a repeat leaves it up");
        std::thread::sleep(Duration::from_millis(300));
        assert!(shown(), "a repeated on does not toggle it off");
        player.show_statistics(false);
        player.show_statistics(false);
        assert!(settle(false), "off hides it");
        std::thread::sleep(Duration::from_millis(300));
        assert!(!shown(), "a repeated off does not toggle it on");
    }

    #[test]
    fn options_given_with_a_file_hold_for_that_file_only() {
        let (tx, rx) = unbounded();
        let player = Player::new(&headless(), move |ev| {
            let _ = tx.send(ev);
        })
        .unwrap();
        let tracks = |want: i64| {
            let deadline = Instant::now() + Duration::from_secs(10);
            while player.mpv.get_property::<i64>("track-list/count").unwrap_or(-1) != want && Instant::now() < deadline
            {
                std::thread::sleep(Duration::from_millis(50));
            }
            player.mpv.get_property::<i64>("track-list/count").unwrap_or(-1)
        };
        // A capture's picture with its sound from elsewhere.
        player.open_with("av://lavfi:testsrc=duration=5", "audio-file=av://lavfi:sine=duration=5");
        assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
        assert_eq!(tracks(2), 2, "the picture and the added sound");
        player.open("av://lavfi:testsrc=duration=5");
        assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
        assert_eq!(tracks(1), 1, "the next file has no added sound");
    }

    #[test]
    fn versions_name_mpv_and_ffmpeg() {
        let player = Player::new(&headless(), |_| {}).unwrap();
        let (mpv, ffmpeg) = player.versions();
        assert!(mpv.starts_with("mpv "), "{mpv}");
        assert!(!ffmpeg.is_empty());
    }

    #[test]
    fn the_mixer_shows_the_app_as_vlc() {
        let player = Player::new(&headless(), |_| {}).unwrap();
        assert_eq!(player.mpv.get_property::<String>("audio-client-name").unwrap(), "VLC");
    }

    #[test]
    fn a_json_log_line_is_one_object() {
        let line = LogFormat::Json.line("cplayer", "info", "say \"hi\"\n");
        let value: serde_json::Value = serde_json::from_str(line.trim_end()).unwrap();
        assert_eq!(value["prefix"], "cplayer");
        assert_eq!(value["level"], "info");
        assert_eq!(value["text"], "say \"hi\"");
        assert_eq!(line.chars().filter(|c| *c == '\n').count(), 1);
    }

    #[test]
    fn a_json_log_records_playback() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vlc2.log");
        let mut config = headless();
        config.log_level = "all=info".into();
        let player = Player::new(&config, |_| {}).unwrap();
        player.set_log(path.to_str().unwrap(), LogFormat::Json, LogDetails::Everything);
        player.open("av://lavfi:sine=frequency=440:duration=1");
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut text = String::new();
        while Instant::now() < deadline {
            text = std::fs::read_to_string(&path).unwrap_or_default();
            if text.lines().any(|line| serde_json::from_str::<serde_json::Value>(line).is_ok()) {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        panic!("no json log line in {text:?}");
    }

    #[test]
    fn log_details_choose_how_much_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let read = |details, name: &str| {
            let path = dir.path().join(name);
            // The terminal level must not decide what the log keeps.
            let player = Player::new(&headless(), |_| {}).unwrap();
            player.set_log(path.to_str().unwrap(), LogFormat::Plain, details);
            player.open("av://lavfi:sine=frequency=440:duration=0.3");
            player.open("/vlc2-missing/file.mkv");
            let deadline = Instant::now() + Duration::from_secs(5);
            while Instant::now() < deadline
                && !std::fs::read_to_string(&path).unwrap_or_default().contains("vlc2-missing")
            {
                std::thread::sleep(Duration::from_millis(50));
            }
            drop(player);
            std::fs::read_to_string(&path).unwrap_or_default()
        };
        let everything = read(LogDetails::Everything, "all.log");
        assert!(everything.lines().any(|line| line.starts_with("[debug]")), "everything keeps debug lines");
        assert!(
            everything.lines().all(|line| line.starts_with('[') && line.contains("][")),
            "plain lines: {everything}"
        );
        let errors = read(LogDetails::Errors, "errors.log");
        assert!(errors.contains("vlc2-missing"), "the failed open is an error: {errors}");
        assert!(errors.lines().all(|line| line.starts_with("[error]") || line.starts_with("[fatal]")), "{errors}");
        let warnings = read(LogDetails::Warnings, "warnings.log");
        assert!(
            warnings.lines().all(|line| ["[error]", "[fatal]", "[warn]"].iter().any(|level| line.starts_with(level)))
        );
    }

    #[test]
    fn the_last_file_reports_its_end() {
        let (tx, rx) = unbounded();
        let player = Player::new(&headless(), move |ev| {
            let _ = tx.send(ev);
        })
        .unwrap();
        player.open("av://lavfi:sine=duration=0.3");
        assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
        assert!(wait_for(&rx, |e| *e == PlayerEvent::Ended(true)));
        // Paused, so the short clip cannot reach its end again before mpv reports
        // `eof-reached` false: mpv only reports a property's latest value.
        player.set_paused(true);
        player.seek_to(0.0);
        assert!(wait_for(&rx, |e| *e == PlayerEvent::Ended(false)), "seeking back leaves the end");
    }

    #[test]
    fn reports_the_size_of_the_picture() {
        let (tx, rx) = unbounded();
        let player = Player::new(&headless(), move |ev| {
            let _ = tx.send(ev);
        })
        .unwrap();
        player.open("av://lavfi:testsrc=size=320x240:rate=10:duration=2");
        assert!(wait_for(&rx, |e| *e == PlayerEvent::VideoSize { width: 320, height: 240 }));
    }

    #[test]
    fn crop_follows_the_next_file_and_comes_off() {
        let (tx, rx) = unbounded();
        let player = Player::new(&headless(), move |ev| {
            let _ = tx.send(ev);
        })
        .unwrap();
        player.open("av://lavfi:testsrc=size=640x360:rate=10:duration=30");
        assert!(wait_for(&rx, |e| *e == PlayerEvent::VideoSize { width: 640, height: 360 }));
        player.crop_to(Some(4.0 / 3.0));
        assert!(wait_for(&rx, |e| *e == PlayerEvent::VideoSize { width: 480, height: 360 }));
        // Another file is cropped to the same aspect from its own size.
        player.open("av://lavfi:testsrc=size=320x180:rate=10:duration=30");
        assert!(wait_for(&rx, |e| *e == PlayerEvent::VideoSize { width: 240, height: 180 }));
        player.crop_to(None);
        assert!(wait_for(&rx, |e| *e == PlayerEvent::VideoSize { width: 320, height: 180 }));
    }

    #[test]
    fn an_audio_file_joins_the_tracks_once() {
        let (tx, rx) = unbounded();
        let player = Player::new(&headless(), move |ev| {
            let _ = tx.send(ev);
        })
        .unwrap();
        player.open("av://lavfi:testsrc=size=320x240:rate=10:duration=30");
        assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
        let dub = "av://lavfi:sine=frequency=330:duration=30";
        let external_audio =
            |tracks: &[Track]| tracks.iter().filter(|t| t.kind == TrackKind::Audio && t.external).count();
        player.add_audio(dub);
        assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::Tracks(tracks) if external_audio(tracks) == 1)));
        // The second add is skipped; the volume change after it marks the end of the check.
        player.add_audio(dub);
        player.set_volume(55.0);
        let twice = std::cell::Cell::new(false);
        assert!(wait_for(&rx, |e| {
            twice.set(twice.get() || matches!(e, PlayerEvent::Tracks(tracks) if external_audio(tracks) > 1));
            *e == PlayerEvent::Volume(55.0)
        }));
        assert!(!twice.get(), "added twice");
    }

    #[test]
    fn pause_and_volume_round_trip() {
        let (tx, rx) = unbounded();
        let player = Player::new(&headless(), move |ev| {
            let _ = tx.send(ev);
        })
        .unwrap();
        player.open("av://lavfi:sine=duration=5");
        assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
        player.set_paused(true);
        assert!(wait_for(&rx, |e| *e == PlayerEvent::Paused(true)));
        player.set_volume(42.0);
        assert!(wait_for(&rx, |e| *e == PlayerEvent::Volume(42.0)));
        player.open("av://lavfi:sine=duration=5");
        assert!(wait_for(&rx, |e| *e == PlayerEvent::Paused(false)), "opening a file plays it");
    }

    #[test]
    fn options_reach_mpv_and_bad_ones_are_ignored() {
        let (tx, rx) = unbounded();
        let player = Player::new(&headless(), move |ev| {
            let _ = tx.send(ev);
        })
        .unwrap();
        player.open("av://lavfi:sine=duration=5");
        assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
        // Rejected names and values must not stop later ones from arriving.
        player.set_option("no-such-option", "1");
        player.set_option("mute", "not a flag");
        player.set_option("mute", "yes");
        assert!(wait_for(&rx, |e| *e == PlayerEvent::Muted(true)));
        player.set_option("volume", "37");
        assert!(wait_for(&rx, |e| *e == PlayerEvent::Volume(37.0)));
    }

    #[test]
    fn seek_moves_position() {
        let (tx, rx) = unbounded();
        let player = Player::new(&headless(), move |ev| {
            let _ = tx.send(ev);
        })
        .unwrap();
        player.open("av://lavfi:sine=duration=30");
        assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
        player.set_paused(true);
        player.seek_to(20.0);
        assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::TimePos(t) if (*t - 20.0).abs() < 0.5)));
        player.seek_by(-5.0);
        assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::TimePos(t) if (*t - 15.0).abs() < 0.5)));
    }

    #[test]
    fn queue_next_and_previous() {
        let (tx, rx) = unbounded();
        let player = Player::new(&headless(), move |ev| {
            let _ = tx.send(ev);
        })
        .unwrap();
        let playing = |rx: &crossbeam_channel::Receiver<PlayerEvent>, hz: &str| {
            wait_for(rx, |e| matches!(e, PlayerEvent::Title(t) if t.contains(hz)))
        };
        player.open("av://lavfi:sine=frequency=440:duration=30");
        player.enqueue("av://lavfi:sine=frequency=880:duration=30");
        assert!(playing(&rx, "440"));
        player.next();
        assert!(playing(&rx, "880"));
        // Already at the end: `next` must not stop playback.
        player.next();
        player.previous();
        assert!(playing(&rx, "440"));
    }

    #[test]
    fn queue_lists_jumps_moves_and_removes() {
        let (tx, rx) = unbounded();
        let player = Player::new(&headless(), move |ev| {
            let _ = tx.send(ev);
        })
        .unwrap();
        let tone = |hz: u32| format!("av://lavfi:sine=frequency={hz}:duration=30");
        let queue_is = |rx: &crossbeam_channel::Receiver<PlayerEvent>, expected: &[(u32, bool)]| {
            let expected: Vec<QueueEntry> =
                expected.iter().map(|&(hz, current)| QueueEntry { path: tone(hz), current }).collect();
            wait_for(rx, |e| matches!(e, PlayerEvent::Queue(queue) if *queue == expected))
        };
        player.open(&tone(440));
        player.enqueue(&tone(550));
        player.enqueue(&tone(660));
        assert!(queue_is(&rx, &[(440, true), (550, false), (660, false)]));
        // mpv drops a jump that arrives while it is still starting a file (seen under load).
        assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
        player.play_queued(2);
        assert!(queue_is(&rx, &[(440, false), (550, false), (660, true)]));
        player.move_queued(0, 1);
        assert!(queue_is(&rx, &[(550, false), (440, false), (660, true)]));
        player.move_queued(2, 0);
        assert!(queue_is(&rx, &[(660, true), (550, false), (440, false)]));
        player.remove_queued(1);
        assert!(queue_is(&rx, &[(660, true), (440, false)]));

        // Shuffling keeps the entries and the playing one; unshuffling restores the order.
        for hz in [770, 880, 990, 1100, 1210, 1320] {
            player.enqueue(&tone(hz));
        }
        let ordered = [
            (660, true),
            (440, false),
            (770, false),
            (880, false),
            (990, false),
            (1100, false),
            (1210, false),
            (1320, false),
        ];
        assert!(queue_is(&rx, &ordered));
        player.shuffle_queue(true);
        let mut wanted: Vec<String> = ordered.iter().map(|&(hz, _)| tone(hz)).collect();
        wanted.sort();
        assert!(wait_for(&rx, |e| match e {
            PlayerEvent::Queue(queue) => {
                let mut paths: Vec<String> = queue.iter().map(|entry| entry.path.clone()).collect();
                let moved = paths != ordered.iter().map(|&(hz, _)| tone(hz)).collect::<Vec<_>>();
                paths.sort();
                moved && paths == wanted && queue.iter().any(|entry| entry.current && entry.path == tone(660))
            }
            _ => false,
        }));
        player.shuffle_queue(false);
        assert!(queue_is(&rx, &ordered));
    }

    #[test]
    fn external_subtitle_is_listed_selected_and_can_be_turned_off() {
        let dir = std::env::temp_dir().join(format!("vlc2-core-subs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let srt = dir.join("Episode_EN.srt");
        std::fs::write(&srt, "1\n00:00:01,000 --> 00:00:02,000\nHello\n").unwrap();

        let (tx, rx) = unbounded();
        let player = Player::new(&headless(), move |ev| {
            let _ = tx.send(ev);
        })
        .unwrap();
        player.open("av://lavfi:sine=duration=30");
        assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
        let subtitles =
            |tracks: &[Track]| tracks.iter().filter(|t| t.kind == TrackKind::Subtitle).cloned().collect::<Vec<_>>();

        player.add_subtitle(srt.to_str().unwrap());
        assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::Tracks(tracks) if subtitles(tracks)
        == [Track {
            id: 1,
            kind: TrackKind::Subtitle,
            title: "Episode_EN.srt".into(),
            selected: true,
            secondary: false,
            external: true,
            image: false,
            file: Some(srt.to_str().unwrap().into()),
            stream: Some(0),
        }])));

        player.select_track(TrackKind::Subtitle, None);
        assert!(wait_for(
            &rx,
            |e| matches!(e, PlayerEvent::Tracks(tracks) if subtitles(tracks).iter().all(|t| !t.selected))
        ));
        // Adding the same file again selects it instead of listing it twice.
        player.add_subtitle(srt.to_str().unwrap());
        assert!(wait_for(
            &rx,
            |e| matches!(e, PlayerEvent::Tracks(tracks) if subtitles(tracks).len() == 1 && subtitles(tracks)[0].selected)
        ));
        player.select_track(TrackKind::Subtitle, None);
        assert!(wait_for(
            &rx,
            |e| matches!(e, PlayerEvent::Tracks(tracks) if subtitles(tracks).iter().all(|t| !t.selected))
        ));
        player.select_track(TrackKind::Subtitle, Some(1));
        assert!(wait_for(
            &rx,
            |e| matches!(e, PlayerEvent::Tracks(tracks) if subtitles(tracks).iter().any(|t| t.selected))
        ));
        // Cycling goes past the last track to "off" and back to the first.
        player.cycle_track(TrackKind::Subtitle);
        assert!(wait_for(
            &rx,
            |e| matches!(e, PlayerEvent::Tracks(tracks) if subtitles(tracks).iter().all(|t| !t.selected))
        ));
        player.cycle_track(TrackKind::Subtitle);
        assert!(wait_for(
            &rx,
            |e| matches!(e, PlayerEvent::Tracks(tracks) if subtitles(tracks).iter().any(|t| t.selected))
        ));
        std::fs::remove_dir_all(dir).unwrap();
    }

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
    fn the_position_is_thinned_while_playing_only() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut position = Position::default();
        let mut passes = |seconds: f64, ms: u64| position.passes(&PlayerEvent::TimePos(seconds), at(ms));
        assert!(passes(1.0, 0));
        assert!(!passes(1.016, 16), "a frame later");
        assert!(!passes(1.033, 33));
        assert!(passes(1.05, 50), "50 ms later");
        assert!(passes(30.0, 60), "a seek");
        let mut position = Position::default();
        assert!(position.passes(&PlayerEvent::Paused(true), at(0)));
        assert!(position.passes(&PlayerEvent::TimePos(2.0), at(1)));
        assert!(position.passes(&PlayerEvent::TimePos(2.04), at(10)), "a frame step while paused");
        assert!(position.passes(&PlayerEvent::Volume(50.0), at(11)), "other events always pass");
    }

    #[test]
    fn crop_keeps_the_centre_at_the_shown_aspect() {
        assert_eq!(crop_size(1920.0, 1080.0, 1.0, 2.35), Some((1920, 817)));
        assert_eq!(crop_size(1920.0, 1080.0, 1.0, 4.0 / 3.0), Some((1440, 1080)));
        assert_eq!(crop_size(1920.0, 1080.0, 1.0, 16.0 / 9.0), None, "already 16:9");
        // Anamorphic DVD: 720x576 stored, 16:9 shown.
        let par = 16.0 / 9.0 * 576.0 / 720.0;
        assert_eq!(crop_size(720.0, 576.0, par, 4.0 / 3.0), Some((540, 576)));
        assert_eq!(crop_size(0.0, 0.0, 1.0, 1.0), None);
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

    /// A fake libavfilter with only these filters, plus `pan`.
    fn only(filters: &'static [&'static str]) -> impl Fn(&str) -> bool {
        move |name| name == "pan" || filters.contains(&name)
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

    #[test]
    fn mpv_plays_each_fallback_spatial_chain() {
        let phones = Spatial::Headphones { sofa: None, hrir: None };
        for (spatial, has) in [
            (phones.clone(), only(&[])),
            (Spatial::Crossfeed, only(&[])),
            (Spatial::Speakers, only(&[])),
            (phones, only(&["crossfeed"])),
        ] {
            let (tx, rx) = unbounded();
            let player = Player::new(&headless(), move |ev| {
                let _ = tx.send(ev);
            })
            .unwrap();
            let effects = AudioEffects { spatial: Some(spatial.clone()), ..AudioEffects::default() };
            player.set_option("af", &audio_filters_with(&effects, None, &has));
            player.open("av://lavfi:sine=duration=1");
            assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
            assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::TimePos(t) if *t > 0.2)), "{spatial:?} plays");
        }
    }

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

    #[test]
    fn mpv_shows_each_visualizer_as_video() {
        for visualizer in [Visualizer::Spectrometer, Visualizer::Scope, Visualizer::Spectrum, Visualizer::Waveform] {
            let (tx, rx) = unbounded();
            let player = Player::new(&headless(), move |ev| {
                let _ = tx.send(ev);
            })
            .unwrap();
            player.set_option("lavfi-complex", &visualizer.graph(320, 180).unwrap());
            player.open("av://lavfi:sine=duration=2");
            assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
            assert!(
                wait_for(&rx, |e| matches!(e, PlayerEvent::VideoSize { width: 320, height: 180, .. })),
                "{visualizer:?} gives a 320x180 picture"
            );
        }
    }

    #[test]
    fn a_visualizer_set_while_a_song_plays_takes_over_the_picture() {
        let (tx, rx) = unbounded();
        let player = Player::new(&headless(), move |ev| {
            let _ = tx.send(ev);
        })
        .unwrap();
        player.open("av://lavfi:sine=duration=5");
        assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
        player.set_graph(&Visualizer::Spectrum.graph(320, 180).unwrap(), 1.0);
        assert!(
            wait_for(&rx, |e| matches!(e, PlayerEvent::VideoSize { width: 320, height: 180, .. })),
            "the graph applies at runtime"
        );
        player.set_graph("", 1.0);
        assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded), "clearing it restarts the file");
        assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::TimePos(t) if *t > 1.2)), "from where it was, with sound");
    }

    #[test]
    fn mpv_plays_through_each_spatial_mode() {
        for spatial in [Spatial::Headphones { sofa: None, hrir: None }, Spatial::Crossfeed, Spatial::Speakers] {
            let (tx, rx) = unbounded();
            let player = Player::new(&headless(), move |ev| {
                let _ = tx.send(ev);
            })
            .unwrap();
            let effects = AudioEffects { spatial: Some(spatial.clone()), ..AudioEffects::default() };
            player.set_option("af", &audio_filters(&effects, None));
            player.open("av://lavfi:sine=duration=1");
            assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
            assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::TimePos(t) if *t > 0.2)), "{spatial:?} plays");
        }
    }

    #[test]
    fn mpv_accepts_the_full_effects_chain() {
        let (tx, rx) = unbounded();
        let player = Player::new(&headless(), move |ev| {
            let _ = tx.send(ev);
        })
        .unwrap();
        let all = AudioEffects {
            stereo_mode: StereoMode::Mono,
            normalize: true,
            loudness_target: None,
            night_mode: true,
            compressor: true,
            compressor_params: None,
            stereo_widening: true,
            karaoke: true,
            chorus: true,
            pitch: 2.0,
            two_pass: true,
            spatial: None,
        };
        let equalizer = Equalizer { preamp: 2.0, bands: vec![(60.0, 3.0)] };
        player.set_option("af", &audio_filters(&all, Some(&equalizer)));
        player.open("av://lavfi:sine=duration=1");
        assert!(wait_for(&rx, |e| *e == PlayerEvent::FileLoaded));
        assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::TimePos(t) if *t > 0.2)), "audio plays through the chain");
    }

    #[test]
    fn chapters_are_listed_and_can_be_jumped_to() {
        // Four seconds of silence as a WAV file, cut into two titled parts by an EDL.
        let dir = std::env::temp_dir().join(format!("vlc2-core-chapters-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let wav = dir.join("silence.wav");
        let samples = 4 * 8000u32;
        let mut bytes = Vec::new();
        bytes.extend(b"RIFF");
        bytes.extend((36 + samples).to_le_bytes());
        bytes.extend(b"WAVEfmt ");
        bytes.extend(16u32.to_le_bytes());
        bytes.extend([1, 0, 1, 0]);
        bytes.extend(8000u32.to_le_bytes());
        bytes.extend(8000u32.to_le_bytes());
        bytes.extend([1, 0, 8, 0]);
        bytes.extend(b"data");
        bytes.extend(samples.to_le_bytes());
        bytes.resize(bytes.len() + samples as usize, 128);
        std::fs::write(&wav, bytes).unwrap();
        let path = wav.to_str().unwrap();

        let (tx, rx) = unbounded();
        let player = Player::new(&headless(), move |ev| {
            let _ = tx.send(ev);
        })
        .unwrap();
        player.set_paused(true);
        player.open(&format!("edl://{path},0,2,title=One;{path},2,2,title=Two"));
        let expected = [Chapter { title: "One".into(), time: 0.0 }, Chapter { title: "Two".into(), time: 2.0 }];
        assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::Chapters(chapters) if *chapters == expected)));

        // The new chapter and the new position are reported in either order.
        player.set_chapter(1);
        let (chapter, position) = (std::cell::Cell::new(false), std::cell::Cell::new(false));
        assert!(wait_for(&rx, |e| {
            match e {
                PlayerEvent::Chapter(Some(1)) => chapter.set(true),
                PlayerEvent::TimePos(seconds) if (*seconds - 2.0).abs() < 0.2 => position.set(true),
                _ => {}
            }
            chapter.get() && position.get()
        }));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn language_codes_become_names() {
        assert_eq!(language_name("eng"), "English");
        assert_eq!(language_name("JA"), "Japanese");
        assert_eq!(language_name("tlh"), "tlh");
        assert_eq!(base_name("/media/subs/The_Wand_S01_EN.srt"), "The_Wand_S01_EN.srt");
    }

    #[test]
    fn unplayable_file_reports_error() {
        let (tx, rx) = unbounded();
        let player = Player::new(&headless(), move |ev| {
            let _ = tx.send(ev);
        })
        .unwrap();
        player.open("/nonexistent/file.mkv");
        assert!(wait_for(&rx, |e| matches!(e, PlayerEvent::EndFile { error: Some(_) })));
    }
}
