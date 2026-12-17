use crossbeam_channel::{Receiver, unbounded};
use qtbridge::{QmlObject, qobject};
use vlc2_core::{Player, PlayerConfig, PlayerEvent, TrackKind};

use crate::notifier::Notifier;
use files::{Recording, notification, numbered_file};

mod audio;
mod controls;
mod events;
mod files;
mod preferences;
mod queue;

/// Number of loudness samples computed per music file; the seek bar resamples them.
const WAVEFORM_BARS: usize = 1024;

/// What the worker threads hand to the Qt thread.
enum Message {
    Player(PlayerEvent),
    /// Loudness overview of the file at `path` (see `vlc2_core::waveform`).
    Waveform {
        path: String,
        peaks: Vec<f32>,
        /// Why there is none, shown over the seek bar; empty when `peaks` came.
        note: String,
    },
    /// A full-size snapshot was written to this file, or none could be made (empty).
    Snapshot(String),
    /// Empty on success, otherwise the speaker test's output error.
    SpeakerTest(String),
    /// The seek bar picture of `step` in the file at `path`; `file` is empty if none could be made.
    ScrubPicture {
        path: String,
        step: u32,
        file: String,
    },
    /// Another app has played sound long enough (see `others`).
    OthersPlaying,
    /// A request from the desktop's media controls (MPRIS).
    Mpris(vlc2_desktop::mpris::Command),
    /// The cues of the subtitle track `source`; empty if they could not be read.
    Cues {
        source: CueSource,
        cues: Vec<vlc2_core::Cue>,
    },
}

/// Where a subtitle track's cues are read from for the subtitle timeline: the media
/// playing, the file holding the track and its stream in that file.
#[derive(Debug, Clone, PartialEq)]
struct CueSource {
    path: String,
    file: String,
    stream: i64,
}

/// The playback engine as the `PlayerBridge` QML singleton.
///
/// mpv events arrive on the core's event thread; they are queued on a channel
/// and drained on the Qt thread by `pump_events`, which the event thread
/// schedules through a `QThreadHandle`.
#[derive(Default)]
pub struct PlayerBridge {
    player: Option<Player>,
    events: Option<(Notifier<Message>, Receiver<Message>)>,
    /// mpv path of the current file.
    path: String,
    position: f64,
    duration: f64,
    paused: bool,
    idle: bool,
    ended: bool,
    video_width: u32,
    video_height: u32,
    volume: f64,
    muted: bool,
    title: String,
    error: String,
    /// JSON array of `{ id, kind: "video" | "audio" | "subtitle", title, selected, external }`.
    tracks: String,
    /// JSON array of `{ name, description, selected }`.
    audio_devices: String,
    /// The `af` value last sent to mpv (D-051).
    audio_filters: String,
    /// Audio without video (cover art at most): QML shows the music layout.
    music: bool,
    artist: String,
    /// JSON array of loudness levels 0..1 over the file; empty until computed.
    waveform: String,
    /// Why the music seek bar has no waveform (a stream, an unreadable file); empty otherwise.
    waveform_note: String,
    /// The last snapshot file `saveFrame` wrote; empty when it failed.
    snapshot: String,
    speaker_testing: bool,
    /// The last numbered snapshot handed out, by folder, prefix and extension: it may not be written yet.
    numbered: Option<((String, String, String), u64)>,
    /// The recording in progress (D-026).
    recording: Option<Recording>,
    /// Its file, or empty.
    recording_file: String,
    /// JSON array of the play queue: `{ path, title, current }`.
    queue: String,
    preferences: preferences::Applied,
    open_policy: controls::OpenPolicy,
    loop_state: controls::Loop,
    /// The configured hardware decoding mode.
    hwdec: String,
    /// The video panel's filters, all in `vf`.
    video_filters: vlc2_core::VideoFilters,
    /// JSON array of `{ title, time }`.
    chapters: String,
    /// Index of the chapter being played, -1 for none.
    chapter: i32,
    /// File URL of the seek bar picture last asked for with `wantScrubPicture`; empty until made.
    scrub_picture: String,
    /// The place of that picture, with its file.
    scrub_wanted: Option<(String, u32)>,
    /// "Visualizer" and its size; `None` when "Disabled" (D-052).
    visualizer: Option<(vlc2_core::Visualizer, u32, u32)>,
    /// Whether mpv draws the visualizer now.
    visualizing: bool,
    /// The file itself is audio only, also while the visualizer's picture makes mpv see video.
    audio_only: bool,
    /// The pitch last reported as unavailable (no `rubberband` in libavfilter).
    pitch_noted: Option<f64>,
    scrub: Option<crate::scrub::Worker>,
    /// Watches other apps' sound while "Pause when another app uses audio" is on.
    others: Option<crate::others::Watcher>,
    /// "Show Subtitle Timeline on Seekbar" (D-059): read the selected subtitle track's cues.
    subtitle_timeline: bool,
    /// The selected subtitle track, when its cues can be read.
    subtitle_source: Option<CueSource>,
    /// The track `subtitle_cues` belong to, or are being read for.
    cues_source: Option<CueSource>,
    /// JSON array of start, end, start, end… in seconds; empty while unknown or off.
    subtitle_cues: String,
    /// The desktop's media controls; `None` without a session bus.
    mpris: Option<vlc2_desktop::mpris::Mpris>,
    /// Counts the files opened, for MPRIS track ids.
    mpris_track: u64,
    /// The playback speed last set (mpv `speed`).
    speed: f64,
    /// Index of the entry playing and the length of the play queue.
    queue_place: (usize, usize),
    /// Keeps the screen awake and the computer from sleeping while playing (D-067).
    inhibitor: Option<vlc2_desktop::inhibit::Inhibitor>,
    /// Last inhibition state sent to `inhibitor`, to avoid waking its thread when unchanged.
    last_keep: vlc2_desktop::inhibit::Keep,
    /// "Stop the screensaver during playback" is off (on as Figma draws it).
    sleep_allowed: bool,
    /// Hardware decoding follows the filter chain unless explicitly overridden.
    sent_video_filters: Option<String>,
}

#[qobject(Singleton, ConvertToCamelCase)]
impl PlayerBridge {
    qproperty!("position", Member = position, Notify = time_changed);
    qproperty!("duration", Member = duration, Notify = time_changed);
    qproperty!("paused", Member = paused, Notify = state_changed);
    qproperty!("idle", Member = idle, Notify = state_changed);
    qproperty!("ended", Member = ended, Notify = state_changed);
    qproperty!("videoWidth", Member = video_width, Notify = video_size_changed);
    qproperty!("videoHeight", Member = video_height, Notify = video_size_changed);
    qproperty!("volume", Member = volume, Notify = audio_changed);
    qproperty!("muted", Member = muted, Notify = audio_changed);
    qproperty!("title", Member = title, Notify = media_changed);
    qproperty!("error", Member = error, Notify = media_changed);
    qproperty!("tracks", Member = tracks, Notify = tracks_changed);
    qproperty!("audioDevices", Member = audio_devices, Notify = tracks_changed);
    qproperty!("audioFilters", Member = audio_filters, Notify = audio_changed);
    qproperty!("path", Member = path, Notify = media_changed);
    qproperty!("music", Member = music, Notify = media_changed);
    qproperty!("artist", Member = artist, Notify = media_changed);
    qproperty!("waveform", Member = waveform, Notify = media_changed);
    qproperty!("waveformNote", Member = waveform_note, Notify = media_changed);
    qproperty!("snapshot", Member = snapshot, Notify = snapshot_changed);
    qproperty!("recording", Member = recording_file, Notify = recording_changed);
    qproperty!("speakerTesting", Member = speaker_testing, Notify = speaker_test_changed);
    qproperty!("queue", Member = queue, Notify = queue_changed);
    qproperty!("chapters", Member = chapters, Notify = chapters_changed);
    qproperty!("chapter", Member = chapter, Notify = chapters_changed);
    qproperty!("scrubPicture", Member = scrub_picture, Notify = scrub_picture_changed);
    qproperty!("subtitleCues", Member = subtitle_cues, Notify = cues_changed);

    #[qsignal]
    fn queue_changed(&mut self);
    #[qsignal]
    fn recording_changed(&mut self);
    #[qsignal]
    fn chapters_changed(&mut self);
    /// The picture's size as shown changed (a new video, or its aspect).
    #[qsignal]
    fn video_size_changed(&mut self);
    /// `saveFrame` finished; see `snapshot`.
    #[qsignal]
    fn snapshot_changed(&mut self);
    #[qsignal]
    fn speaker_test_changed(&mut self);
    #[qsignal]
    fn scrub_picture_changed(&mut self);
    #[qsignal]
    fn cues_changed(&mut self);
    /// The desktop's media controls ask to open `url`, to bring the window up, or to quit.
    #[qsignal]
    fn open_requested(&mut self, url: String);
    #[qsignal]
    fn raise_requested(&mut self);
    #[qsignal]
    fn quit_requested(&mut self);

    /// "Stop the screensaver during playback" (D-067): keep the screen on while a video
    /// plays, and the computer from sleeping while anything plays.
    fn set_keep_awake(&mut self, on: bool) {
        let allow_sleep = !on;
        if self.sleep_allowed != allow_sleep {
            self.sleep_allowed = allow_sleep;
            self.publish();
        }
    }

    /// "Show Subtitle Timeline on Seekbar" (D-059): while on, `subtitleCues` follows the selected subtitle track.
    fn set_subtitle_timeline(&mut self, on: bool) {
        if self.subtitle_timeline == on {
            return;
        }
        self.subtitle_timeline = on;
        self.refresh_cues();
    }

    /// "Pause when another app uses audio" (D-041): while on, playback pauses once
    /// another app has played sound for 2 s; it never resumes by itself.
    fn set_pause_for_others(&mut self, on: bool) {
        let notifier = self.notifier().filter(|_| on);
        let watcher = self.others.get_or_insert_with(crate::others::Watcher::default);
        let Some(notifier) = notifier else {
            watcher.stop();
            return;
        };
        watcher.start(move || notifier.send(Message::OthersPlaying));
    }

    /// Asks for the picture at `fraction` (0..1) of the current local video for the
    /// seek bar; `scrubPicture` follows, at once from the cache or when it is made.
    /// It is cleared while the place has no picture yet, and for music and streams.
    #[qslot]
    fn want_scrub_picture(&mut self, fraction: f64) {
        let step = crate::scrub::step(fraction);
        if self.scrub_wanted.as_ref().is_some_and(|(path, wanted)| *path == self.path && *wanted == step) {
            return;
        }
        let target = crate::paths::dirs()
            .map(|dirs| dirs.cache_dir())
            .filter(|_| !self.music && self.duration > 0.0)
            .and_then(|cache| crate::scrub::picture_path(cache, std::path::Path::new(&self.path), step));
        self.scrub_wanted = Some((self.path.clone(), step));
        let Some(target) = target else {
            self.show_scrub_picture(String::new());
            return;
        };
        if target.exists() {
            self.show_scrub_picture(crate::paths::file_url(&target));
            return;
        }
        self.show_scrub_picture(String::new());
        if self.scrub.is_none() {
            let Some(notifier) = self.notifier() else {
                return;
            };
            self.scrub = Some(crate::scrub::Worker::start(move |wanted, made| {
                let file = if made { crate::paths::file_url(&wanted.target) } else { String::new() };
                notifier.send(Message::ScrubPicture { path: wanted.path, step: wanted.step, file });
            }));
        }
        let seconds = crate::scrub::seconds(step, self.duration);
        if let Some(worker) = &self.scrub {
            worker.want(crate::scrub::Wanted { path: self.path.clone(), step, seconds, target });
        }
    }
    #[qsignal]
    fn speaker_test_finished(&mut self, error: String);

    /// A left-then-right tone on the current output, without changing playback.
    #[qslot]
    fn test_stereo(&mut self) {
        if self.speaker_testing {
            return;
        }
        let notifier = self.notifier();
        let (Some(player), Some(notifier)) = (&self.player, notifier) else {
            self.speaker_test_finished("The audio player is not ready.".into());
            return;
        };
        let finished = player.test_stereo();
        self.speaker_testing = true;
        self.speaker_test_changed();
        std::thread::spawn(move || {
            let error = match finished.recv() {
                Ok(Ok(())) => String::new(),
                Ok(Err(error)) => error.to_string(),
                Err(_) => "The speaker test stopped before it could finish.".into(),
            };
            notifier.send(Message::SpeakerTest(error));
        });
    }

    /// Writes the frame being shown, at the video's own size, to `file` (its type by
    /// extension) on a worker thread; `snapshot` then names the file, or is empty if
    /// no picture could be made (streams, audio).
    #[qslot]
    fn save_frame(&mut self, file: String) {
        let Some(notifier) = self.notifier() else {
            return;
        };
        let (path, position) = (self.path.clone(), self.position);
        std::thread::spawn(move || {
            let saved = match vlc2_core::frame(&path, position, std::path::Path::new(&file)) {
                Ok(true) => file,
                Ok(false) => String::new(),
                Err(err) => {
                    tracing::warn!("no snapshot of {path}: {err}");
                    String::new()
                }
            };
            notifier.send(Message::Snapshot(saved));
        });
    }
    /// Starts recording what plays into `file`, or stops the recording in progress (D-026). A local
    /// file is cut from the file between the positions where recording started and stopped, without
    /// re-encoding (when `ffmpeg` is installed); a stream is written by mpv as it plays (`stream-record`).
    #[qslot]
    fn toggle_recording(&mut self, file: String) {
        if let Some(recording) = self.recording.take() {
            self.recording_file.clear();
            self.recording_changed();
            if !recording.cut {
                self.with(|p| p.set_option("stream-record", ""));
                return;
            }
            std::thread::spawn(move || {
                let Recording { source, from, until, file, .. } = recording;
                if let Err(err) =
                    vlc2_core::clip(std::path::Path::new(&source), from, until, std::path::Path::new(&file))
                {
                    tracing::warn!("no recording of {source}: {err}");
                }
            });
            return;
        }
        if self.idle {
            return;
        }
        let cut = self.path.starts_with('/') && vlc2_core::can_clip();
        if !cut {
            self.with(|p| p.set_option("stream-record", &file));
        }
        self.recording_file = file.clone();
        self.recording =
            Some(Recording { source: self.path.clone(), from: self.position, until: self.position, file, cut });
        self.recording_changed();
    }

    /// The next free name `<folder>/<prefix><number>.<extension>` for numbered snapshots.
    #[qslot]
    fn numbered_snapshot(&mut self, folder: String, prefix: String, extension: String) -> String {
        let after = match &self.numbered {
            Some(((f, p, e), number)) if (f, p, e) == (&folder, &prefix, &extension) => *number,
            _ => 0,
        };
        let (file, number) = numbered_file(std::path::Path::new(&folder), &prefix, &extension, after);
        self.numbered = Some(((folder, prefix, extension), number));
        file.display().to_string()
    }

    /// A file finished opening: its own and its neighbouring tracks are known to mpv.
    #[qsignal]
    fn file_loaded(&mut self);
    #[qsignal]
    fn time_changed(&mut self);
    #[qsignal]
    fn state_changed(&mut self);
    #[qsignal]
    fn audio_changed(&mut self);
    #[qsignal]
    fn media_changed(&mut self);
    #[qsignal]
    fn tracks_changed(&mut self);

    /// Raw `mpv_handle*` for `MpvVideoItem.mpvHandle`; creates the player on
    /// first use. Returns 0 if mpv could not be created.
    #[qslot]
    fn handle(&mut self) -> i64 {
        if self.player.is_none() {
            self.start();
        }
        self.player.as_ref().map_or(0, |p| p.raw_handle() as i64)
    }

    #[qslot]
    fn open(&mut self, url: String) {
        self.open_with(url, String::new());
    }

    /// Plays or appends the requested items according to the playback settings.
    /// An item is a URL, or `{url, options}` with mpv options for that file alone (a capture's sound).
    /// XSPF playlists (VLC's own) open as their entries; mpv reads the other kinds itself.
    #[qslot]
    fn play_all(&mut self, items: String) {
        let action = self.open_policy.action(self.idle);
        let entries = match files::playback_entries(&items) {
            Ok(entries) => entries,
            Err(err) => {
                tracing::warn!("invalid playback list: {err}");
                return;
            }
        };
        let mut entries = entries.into_iter();
        if action != controls::Opening::Append {
            let Some((url, options)) = entries.next() else {
                return;
            };
            self.open_with(url, options);
        }
        for (url, options) in entries {
            self.enqueue_with(url, options);
        }
        if action == controls::Opening::Pause {
            self.set_paused(true);
        }
    }

    /// Opens `url` with mpv options for it alone (`name=value,...`).
    fn open_with(&mut self, url: String, options: String) {
        self.error.clear();
        self.media_changed();
        self.with(|p| p.open_with(&url, &options));
    }

    /// Queues `url` with mpv options for it alone, like `open_with`.
    fn enqueue_with(&mut self, url: String, options: String) {
        self.with(|p| p.enqueue_with(&url, &options));
    }

    #[qslot]
    fn enqueue(&mut self, url: String) {
        self.enqueue_with(url, String::new());
    }

    #[qslot]
    fn set_speed(&mut self, speed: f64) {
        self.set_option("speed".into(), speed.to_string());
    }

    #[qslot]
    fn set_reverse(&self, on: bool) {
        self.with(|p| p.set_option("play-direction", if on { "backward" } else { "forward" }));
    }

    #[qslot]
    fn repeat_queue(&self, on: bool) {
        self.with(|p| p.set_option("loop-playlist", if on { "inf" } else { "no" }));
    }

    #[qslot]
    fn set_osd_font(&self, family: String) {
        if let Some(dir) = crate::context::font_directory() {
            self.with(|p| {
                p.set_option("osd-fonts-dir", &dir.to_string_lossy());
                p.set_option("osd-font", &family);
            });
        }
    }

    #[qslot]
    fn step_speed(&self, speed: f64, direction: i32) -> f64 {
        controls::step_speed(speed, direction)
    }

    #[qslot]
    fn step_delay(&self, position: f64, seconds: f64) -> f64 {
        controls::step_delay(position, seconds)
    }

    #[qslot]
    fn delay_milliseconds(&self, position: f64) -> f64 {
        controls::delay_ms(position)
    }

    /// Returns the number of marks, for the shortcut's on-screen feedback.
    #[qslot]
    fn step_ab_loop(&mut self) -> i32 {
        self.loop_state = self.loop_state.advance();
        self.with(|p| self.loop_state.apply(self.position, |key, value| p.set_option(key, value)));
        self.loop_state as i32
    }

    // mpv retains both loop points across files. VLC ends the loop with the file.
    fn reset_ab_loop(&mut self) {
        if self.loop_state != controls::Loop::Off {
            self.loop_state = controls::Loop::Off;
            self.with(|p| self.loop_state.apply(self.position, |key, value| p.set_option(key, value)));
        }
    }

    fn set_option(&mut self, name: String, value: String) {
        if name == "hwdec" {
            // An explicit decoding preference supersedes the mode set with the filter chain.
            self.sent_video_filters = None;
        }
        if name == "speed" {
            self.speed = value.parse().unwrap_or(1.0);
            self.publish();
        }
        self.with(|p| p.set_option(&name, &value));
    }

    /// Writes mpv's log to `path` ("" for none): `json` one object per line, otherwise text;
    /// `details` is "Errors only", "Warnings" or "Everything".
    fn set_log(&mut self, path: String, json: bool, details: String) {
        let format = if json { vlc2_core::LogFormat::Json } else { vlc2_core::LogFormat::Plain };
        self.with(|p| p.set_log(&path, format, vlc2_core::LogDetails::from_name(&details)));
    }

    #[qslot]
    fn apply_playback(&mut self, snapshot: String, language: String) {
        match serde_json::from_str::<crate::settings::Rows>(&snapshot) {
            Ok(rows) => self.apply_preferences(&rows, &language),
            Err(err) => tracing::warn!("invalid playback settings: {err}"),
        }
    }

    #[qslot]
    fn change_panel_row(&mut self, key: String, json: String, index: i32) {
        match serde_json::from_str(&json) {
            Ok(value) => self.panel_change(&key, value, index),
            Err(err) => tracing::warn!("invalid value for panel row {key}: {err}"),
        }
    }

    #[qslot]
    fn crop_edges(&mut self, top: u32, bottom: u32, left: u32, right: u32) {
        let crop = preferences::panel::edge_crop(self.video_width, self.video_height, top, bottom, left, right);
        self.set_option("video-crop".into(), crop);
    }

    #[qslot]
    fn compressor_bands(&self) -> Vec<String> {
        audio::compressor_bands()
    }

    #[qslot]
    fn compressor_value(&self, band: String, position: f64) -> f64 {
        audio::compressor_value(&band, position)
    }

    fn apply_audio(&mut self, rows: &crate::settings::Rows) {
        let effects = rows.effects();
        let equalizer = rows.equalizer();
        let af = vlc2_core::audio_filters(&effects, equalizer.as_ref());
        // Said once per pitch asked for, not on every other effect change.
        let unavailable = vlc2_core::pitch_unavailable(&effects).then_some(effects.pitch);
        if unavailable.is_some() && unavailable != self.pitch_noted {
            self.show_text("Pitch shift unavailable: this FFmpeg has no rubberband".to_owned(), 3000);
        }
        self.pitch_noted = unavailable;
        if self.audio_filters == af {
            return;
        }
        self.audio_filters = af;
        self.with(|p| p.set_option("af", &self.audio_filters));
        self.audio_changed();
    }

    /// "Visualizer" and "Visualization size" (D-052): `name` is "Spectometer" (Figma's
    /// spelling), "Scope", "Spectrum" or "Waveform", anything else none; `size` is
    /// "Small", "Large" or anything else for the window's default.
    fn set_visualizer(&mut self, name: String, size: String) {
        let visualizer = vlc2_core::Visualizer::from_name(&name);
        let (width, height) = match size.as_str() {
            "Small" => (640, 360),
            "Large" => (1920, 1080),
            _ => (1280, 720),
        };
        let wanted = visualizer.map(|v| (v, width, height));
        if wanted == self.visualizer {
            return;
        }
        self.visualizer = wanted;
        if self.refresh_visualizer(true) {
            self.media_changed();
        }
    }

    #[qslot]
    fn play_queued(&mut self, index: i32) {
        if let (Some(p), Ok(index)) = (&self.player, usize::try_from(index)) {
            p.play_queued(index);
        }
    }

    #[qslot]
    fn remove_queued(&mut self, index: i32) {
        if let (Some(p), Ok(index)) = (&self.player, usize::try_from(index)) {
            p.remove_queued(index);
        }
    }

    #[qslot]
    fn move_queued(&mut self, from: i32, to: i32) {
        if let (Some(p), Ok(from), Ok(to)) = (&self.player, usize::try_from(from), usize::try_from(to)) {
            p.move_queued(from, to);
        }
    }

    #[qslot]
    fn sort_queue(&self, entries: String, order: String) {
        let Ok(entries) = serde_json::from_str::<Vec<queue::Entry>>(&entries) else {
            tracing::warn!("invalid queue for sorting");
            return;
        };
        self.with(|player| {
            for (from, to) in queue::moves(&entries, &order) {
                player.move_queued(from, to);
            }
        });
    }

    #[qslot]
    fn shuffle_queue(&mut self, shuffled: bool) {
        self.with(|p| p.shuffle_queue(shuffled));
    }

    #[qslot]
    fn next(&mut self) {
        self.with(|p| p.next());
    }

    #[qslot]
    fn previous(&mut self) {
        self.with(|p| p.previous());
    }

    #[qslot]
    fn stop(&mut self) {
        self.with(|p| p.stop());
    }

    #[qslot]
    fn toggle_pause(&mut self) {
        self.with(|p| p.toggle_pause());
    }

    #[qslot]
    fn set_paused(&mut self, paused: bool) {
        self.with(|p| p.set_paused(paused));
    }

    #[qslot]
    fn seek(&mut self, seconds: f64) {
        self.with(|p| p.seek_to(seconds));
    }

    #[qslot]
    fn seek_by(&mut self, seconds: f64) {
        self.with(|p| p.seek_by(seconds));
    }

    #[qslot]
    fn set_volume(&mut self, percent: f64) {
        self.with(|p| p.set_volume(percent));
    }

    #[qslot]
    fn set_muted(&mut self, muted: bool) {
        self.with(|p| p.set_muted(muted));
    }

    /// Overlay text and Advanced noise reduction. `font` is the bundled face drawtext should use.
    fn set_video_extras(&mut self, text: String, place: String, denoise: f64, font: String) {
        self.video_filters.set_extras(&text, &place, denoise, &font);
        self.apply_video_filters();
    }

    /// Mirrors the picture: "hflip", "vflip" or "" for none. The filter works on
    /// frames in system memory, so hardware decoding copies its frames back while it is on.
    fn set_flip(&mut self, filter: String) {
        self.video_filters.flip = filter;
        self.apply_video_filters();
    }

    /// "Deinterlacing" (`mode`: Automatic, On, Off) and its "Method" (Automatic is mpv's own choice).
    fn set_deinterlace(&mut self, mode: String, method: String) {
        let (option, filter) = vlc2_core::deinterlacing(&mode, &method);
        self.video_filters.deinterlacer = filter;
        self.with(|p| p.set_option("deinterlace", option));
        self.apply_video_filters();
    }

    fn apply_video_filters(&mut self) {
        let chain = self.video_filters.chain();
        if self.sent_video_filters.as_ref() == Some(&chain) {
            return;
        }
        if let Some(p) = &self.player {
            p.set_option("hwdec", self.video_filters.hwdec(&self.hwdec));
            p.set_option("vf", &chain);
            self.sent_video_filters = Some(chain);
        }
    }

    #[qslot]
    fn set_chapter(&mut self, index: i32) {
        if let (Some(p), Ok(index)) = (&self.player, usize::try_from(index)) {
            p.set_chapter(index);
        }
    }

    #[qslot]
    fn frame_step(&mut self, forward: bool) {
        self.with(|p| p.frame_step(forward));
    }

    /// Switches to the next "audio" or "subtitle" track.
    #[qslot]
    fn cycle_track(&mut self, kind: String) {
        self.with(|p| p.cycle_track(TrackKind::from_name(&kind)));
    }

    /// Shows `id` as the second subtitle, or clears it when it is already the second one. A negative id clears it.
    #[qslot]
    fn set_secondary_subtitle(&mut self, id: i64) {
        self.with(|p| p.select_secondary_subtitle((id >= 0).then_some(id)));
    }

    /// Selects a track by `kind` ("video", "audio", "subtitle"); a negative id turns that kind off.
    #[qslot]
    fn select_track(&mut self, kind: String, id: i64) {
        self.with(|p| p.select_track(TrackKind::from_name(&kind), (id >= 0).then_some(id)));
    }

    /// Adds an audio file (path or `file://` URL) to the playing media's tracks.
    #[qslot]
    fn add_audio(&mut self, url: String) {
        self.with(|p| p.add_audio(&crate::paths::local_path(&url)));
    }

    /// Loads a subtitle file (path or `file://` URL) and selects it.
    #[qslot]
    fn add_subtitle(&mut self, url: String) {
        self.with(|p| p.add_subtitle(&crate::paths::local_path(&url)));
    }

    /// Crops the picture's centre to `aspect` (width / height), also for the next files; 0 shows it whole.
    fn crop_to(&mut self, aspect: f64) {
        self.with(|p| p.crop_to((aspect > 0.0).then_some(aspect)));
    }

    /// `{"mpv": "mpv 0.41.0", "ffmpeg": "…"}` for the About dialog; empty values without a player.
    #[qslot]
    fn versions(&self) -> String {
        let (mpv, ffmpeg) = self.player.as_ref().map(Player::versions).unwrap_or_default();
        serde_json::json!({ "mpv": mpv, "ffmpeg": ffmpeg }).to_string()
    }

    /// A desktop notification naming what started playing ("Show a popup when the track
    /// changes"), through `notify-send`. Without it, or without a notification service, nothing shows.
    #[qslot]
    fn notify_track(&mut self) {
        let args = notification(&self.title, &self.artist, &self.path);
        match std::process::Command::new("notify-send").args(&args).spawn() {
            // Reaped on its own thread so it never blocks the UI.
            Ok(mut child) => drop(std::thread::spawn(move || child.wait())),
            Err(error) => tracing::warn!("cannot show the track notification: {error}"),
        }
    }

    /// mpv's statistics overlay over the picture, on or off.
    #[qslot]
    fn show_statistics(&mut self, on: bool) {
        self.with(|p| p.show_statistics(on));
    }

    /// A short message over the picture (shortcut feedback, the file name at start).
    #[qslot]
    fn show_text(&mut self, text: String, milliseconds: i32) {
        self.with(|p| p.show_text(&text, std::time::Duration::from_millis(u64::try_from(milliseconds).unwrap_or(0))));
    }

    #[qslot]
    fn set_audio_device(&mut self, name: String) {
        self.with(|p| p.set_audio_device(&name));
    }

    /// Applies queued mpv events. Scheduled by the event thread.
    fn pump_events(&mut self) {
        let Some((_, rx)) = &self.events else {
            return;
        };
        let rx = rx.clone();
        let mut publish_needed = false;
        for message in rx.try_iter() {
            match message {
                Message::Player(event) => publish_needed |= self.apply(event),
                Message::Waveform { path, peaks, note } if path == self.path => {
                    self.waveform = events::waveform_json(peaks);
                    self.waveform_note = note;
                    self.media_changed();
                }
                Message::Waveform { .. } => {}
                Message::Snapshot(file) => {
                    self.snapshot = file;
                    self.snapshot_changed();
                }
                Message::SpeakerTest(error) => {
                    self.speaker_testing = false;
                    self.speaker_test_changed();
                    if !error.is_empty() {
                        tracing::warn!("speaker test failed: {error}");
                    }
                    self.speaker_test_finished(error);
                }
                Message::OthersPlaying => {
                    if !self.paused && !self.idle && !self.ended {
                        tracing::info!("another app plays sound: pausing");
                        if let Some(player) = &self.player {
                            player.set_paused(true);
                        }
                    }
                }
                Message::ScrubPicture { path, step, file } => {
                    if self.scrub_wanted == Some((path, step)) {
                        self.show_scrub_picture(file);
                    }
                }
                Message::Mpris(command) => self.obey(command),
                Message::Cues { source, cues } => {
                    if self.cues_source.as_ref() == Some(&source) {
                        self.subtitle_cues = events::list_json(cues.into_iter().flat_map(|cue| [cue.start, cue.end]));
                        self.cues_changed();
                    }
                }
            }
        }
        if publish_needed {
            self.publish();
        }
    }
}

impl PlayerBridge {
    /// Runs `f` on the player, once it runs.
    fn with<R>(&self, f: impl FnOnce(&Player) -> R) {
        if let Some(p) = &self.player {
            f(p);
        }
    }

    /// A visualizer turns an audio-only file into video, as in VLC 3 (D-052): sets `visualizing`
    /// and `music` from the chosen visualizer and the file, and tells mpv when the graph changes
    /// (always with `graph_changed`). Returns whether `music` changed.
    fn refresh_visualizer(&mut self, graph_changed: bool) -> bool {
        let visualizing = self.visualizer.is_some() && self.audio_only;
        if graph_changed || visualizing != self.visualizing {
            self.visualizing = visualizing;
            self.apply_visualizer();
        }
        let music = self.audio_only && !visualizing;
        std::mem::replace(&mut self.music, music) != music
    }

    /// Sends the visualizer graph to mpv, or clears it.
    fn apply_visualizer(&self) {
        let graph = match (self.visualizing, self.visualizer) {
            (true, Some((visualizer, width, height))) => visualizer.graph(width, height).unwrap_or_default(),
            _ => String::new(),
        };
        self.with(|p| p.set_graph(&graph, self.position));
    }

    fn show_scrub_picture(&mut self, url: String) {
        if self.scrub_picture != url {
            self.scrub_picture = url;
            self.scrub_picture_changed();
        }
    }

    fn start(&mut self) {
        let settings = crate::settings();
        let config = PlayerConfig {
            hwdec: std::env::var("VLC2_HWDEC").unwrap_or_else(|_| settings.playback.hwdec.clone()),
            ipc_server: std::env::var("VLC2_MPV_IPC").ok(),
            // The app tests' "null": no sound server is reachable from the sealed session.
            audio_output: std::env::var("VLC2_AO").ok(),
            ..PlayerConfig::default()
        };
        let (tx, rx) = unbounded();
        let notifier = Notifier::new(tx, self.get_thread_handle(), Self::pump_events);
        let events = notifier.clone();
        let commands = notifier.clone();
        self.hwdec = config.hwdec.clone();
        self.speed = 1.0;
        match vlc2_desktop::mpris::Mpris::start(None, move |command| commands.send(Message::Mpris(command))) {
            Ok(mpris) => self.mpris = Some(mpris),
            Err(err) => tracing::info!("no MPRIS (desktop media controls): {err}"),
        }
        match vlc2_desktop::inhibit::Inhibitor::start(None) {
            Ok(inhibitor) => self.inhibitor = Some(inhibitor),
            Err(err) => tracing::info!("no sleep inhibition: {err}"),
        }
        match Player::new(&config, move |event| events.send(Message::Player(event))) {
            Ok(player) => {
                player.set_volume(settings.audio.volume);
                player.set_muted(settings.audio.muted);
                self.player = Some(player);
                self.events = Some((notifier, rx));
            }
            Err(err) => {
                tracing::error!("cannot start player: {err}");
                self.error = err.to_string();
                self.media_changed();
            }
        }
    }

    /// A way back to the Qt thread for a worker; `None` until the player runs.
    fn notifier(&mut self) -> Option<Notifier<Message>> {
        Some(self.events.as_ref()?.0.clone())
    }

    /// Decodes the current file on a worker thread; the result arrives as a `Message::Waveform`.
    fn compute_waveform(&mut self) {
        let Some(notifier) = self.notifier() else {
            return;
        };
        let path = self.path.clone();
        std::thread::spawn(move || {
            let (peaks, note) = match vlc2_core::waveform(&path, WAVEFORM_BARS) {
                Ok(peaks) => (peaks, String::new()),
                Err(err) => {
                    tracing::warn!("no waveform for {path}: {err}");
                    (Vec::new(), "No waveform: the file could not be read".to_owned())
                }
            };
            notifier.send(Message::Waveform { path, peaks, note });
        });
    }

    /// Reads the selected subtitle track's cues on a worker thread when the timeline
    /// wants them and they are not read yet; clears them otherwise.
    fn refresh_cues(&mut self) {
        let wanted = self.subtitle_source.clone().filter(|_| self.subtitle_timeline);
        if wanted == self.cues_source {
            return;
        }
        self.cues_source = wanted.clone();
        if !self.subtitle_cues.is_empty() {
            self.subtitle_cues.clear();
            self.cues_changed();
        }
        let (Some(source), Some(notifier)) = (wanted, self.notifier()) else {
            return;
        };
        std::thread::spawn(move || {
            let cues = vlc2_core::subtitle_cues(&source.file, source.stream).unwrap_or_else(|err| {
                tracing::warn!("no subtitle cues in {}: {err}", source.file);
                Vec::new()
            });
            notifier.send(Message::Cues { source, cues });
        });
    }
}
