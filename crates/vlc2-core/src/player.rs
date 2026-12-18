//! The mpv instance that plays: its threads, the commands sent to it and the events it reports.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;

use libmpv2::events::{Event, PropertyData};
use libmpv2::{Format, Mpv};

use crate::logging::{Log, LogDetails, LogFormat, LogSink};
use crate::state::{PlayerEvent, loaded_track, read_audio_devices, read_chapters, read_media, read_queue, read_tracks};
use crate::{Result, TrackKind, ensure_c_numeric_locale, lock, pipewire, stereo_test};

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
    pub(crate) mpv: Arc<Mpv>,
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
            init.set_property("audio-client-name", "MediaCone")?;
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
        // An unavailable property (no file): libmpv2 7 reports it, 6 dropped it; the arms below read any value.
        (_, PropertyData::None) => return None,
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

#[cfg(test)]
mod tests;
