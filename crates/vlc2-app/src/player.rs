use crossbeam_channel::{Receiver, Sender, unbounded};
use qtbridge::{QmlObject, qobject};
use serde_json::json;
use vlc2_core::{Player, PlayerConfig, PlayerEvent, TrackKind};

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
/// and drained on the Qt thread by `pumpEvents`, which the event thread
/// schedules through a `QmlMethodInvoker`.
#[derive(Default)]
pub struct PlayerBridge {
    player: Option<Player>,
    events: Option<(Sender<Message>, Receiver<Message>)>,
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
    numbered: (String, u64),
    /// JSON array of the play queue: `{ path, title, current }`.
    queue: String,
    /// The configured hardware decoding mode.
    hwdec: String,
    /// The flip filter of the video panel and the chosen deinterlacer; both end up in `vf`.
    flip: String,
    deinterlacer: String,
    /// On-screen text and noise reduction from the Overlay and Advanced sections (D-070).
    marquee: String,
    denoise: String,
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
    /// "Stop the screensaver during playback" is off (on as Figma draws it).
    sleep_allowed: bool,
    /// What the inhibitor was last asked for.
    kept: vlc2_desktop::inhibit::Keep,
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
    qproperty!("speakerTesting", Member = speaker_testing, Notify = speaker_test_changed);
    qproperty!("queue", Member = queue, Notify = queue_changed);
    qproperty!("chapters", Member = chapters, Notify = chapters_changed);
    qproperty!("chapter", Member = chapter, Notify = chapters_changed);
    qproperty!("scrubPicture", Member = scrub_picture, Notify = scrub_picture_changed);
    qproperty!("subtitleCues", Member = subtitle_cues, Notify = cues_changed);

    #[qsignal]
    fn queue_changed(&mut self);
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
    #[qslot]
    fn set_keep_awake(&mut self, on: bool) {
        self.sleep_allowed = !on;
        self.publish();
    }

    /// "Show Subtitle Timeline on Seekbar" (D-059): while on, `subtitleCues` follows the selected subtitle track.
    #[qslot]
    fn set_subtitle_timeline(&mut self, on: bool) {
        self.subtitle_timeline = on;
        self.refresh_cues();
    }

    /// "Pause when another app uses audio" (D-041): while on, playback pauses once
    /// another app has played sound for 2 s; it never resumes by itself.
    #[qslot]
    fn set_pause_for_others(&mut self, on: bool) {
        let (events, invoker) = (self.events.clone(), self.get_qml_method_invoker());
        let watcher = self.others.get_or_insert_with(crate::others::Watcher::default);
        let Some((tx, _)) = events.filter(|_| on) else {
            watcher.stop();
            return;
        };
        watcher.start(move || {
            if tx.send(Message::OthersPlaying).is_ok() {
                invoker.invoke_method("pumpEvents");
            }
        });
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
        let cache = directories::ProjectDirs::from("org", "vlc2", "vlc2").map(|dirs| dirs.cache_dir().to_owned());
        let target = cache
            .filter(|_| !self.music && self.duration > 0.0)
            .and_then(|cache| crate::scrub::picture_path(&cache, std::path::Path::new(&self.path), step));
        self.scrub_wanted = Some((self.path.clone(), step));
        let Some(target) = target else {
            self.show_scrub_picture(String::new());
            return;
        };
        if target.exists() {
            self.show_scrub_picture(file_url(&target));
            return;
        }
        self.show_scrub_picture(String::new());
        if self.scrub.is_none() {
            let Some((tx, _)) = self.events.clone() else {
                return;
            };
            let invoker = self.get_qml_method_invoker();
            self.scrub = Some(crate::scrub::Worker::start(move |wanted, made| {
                let file = if made { file_url(&wanted.target) } else { String::new() };
                if tx.send(Message::ScrubPicture { path: wanted.path, step: wanted.step, file }).is_ok() {
                    invoker.invoke_method("pumpEvents");
                }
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
        let (Some(player), Some((tx, _))) = (&self.player, self.events.clone()) else {
            self.speaker_test_finished("The audio player is not ready.".into());
            return;
        };
        let finished = player.test_stereo();
        let invoker = self.get_qml_method_invoker();
        self.speaker_testing = true;
        self.speaker_test_changed();
        std::thread::spawn(move || {
            let error = match finished.recv() {
                Ok(Ok(())) => String::new(),
                Ok(Err(error)) => error.to_string(),
                Err(_) => "The speaker test stopped before it could finish.".into(),
            };
            if tx.send(Message::SpeakerTest(error)).is_ok() {
                invoker.invoke_method("pumpEvents");
            }
        });
    }

    /// Writes the frame being shown, at the video's own size, to `file` (its type by
    /// extension) on a worker thread; `snapshot` then names the file, or is empty if
    /// no picture could be made (streams, audio).
    #[qslot]
    fn save_frame(&mut self, file: String) {
        let Some((tx, _)) = self.events.clone() else {
            return;
        };
        let (path, position, invoker) = (self.path.clone(), self.position, self.get_qml_method_invoker());
        std::thread::spawn(move || {
            let saved = match vlc2_core::frame(&path, position, std::path::Path::new(&file)) {
                Ok(true) => file,
                Ok(false) => String::new(),
                Err(err) => {
                    tracing::warn!("no snapshot of {path}: {err}");
                    String::new()
                }
            };
            if tx.send(Message::Snapshot(saved)).is_ok() {
                invoker.invoke_method("pumpEvents");
            }
        });
    }
    /// Whether recordings of local files can be cut from the file (`ffmpeg` is installed).
    #[qslot]
    fn can_clip(&self) -> bool {
        vlc2_core::can_clip()
    }

    /// Writes `from`..`to` seconds of the local file `source` to `file` without re-encoding, on a worker thread.
    #[qslot]
    fn save_clip(&self, source: String, from: f64, to: f64, file: String) {
        std::thread::spawn(move || {
            if let Err(err) = vlc2_core::clip(std::path::Path::new(&source), from, to, std::path::Path::new(&file)) {
                tracing::warn!("no recording of {source}: {err}");
            }
        });
    }

    /// The next free name `<folder>/<prefix><number>.<extension>` for numbered snapshots.
    #[qslot]
    fn numbered_snapshot(&mut self, folder: String, prefix: String, extension: String) -> String {
        let series = format!("{folder}\0{prefix}\0{extension}");
        let after = if self.numbered.0 == series { self.numbered.1 } else { 0 };
        let (file, number) = numbered_file(std::path::Path::new(&folder), &prefix, &extension, after);
        self.numbered = (series, number);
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
        self.error.clear();
        self.media_changed();
        if let Some(p) = &self.player {
            p.open(&url);
        }
    }

    /// Opens `url` with mpv options for it alone (`name=value,...`), such as a capture's sound.
    #[qslot]
    fn open_with(&mut self, url: String, options: String) {
        self.error.clear();
        self.media_changed();
        if let Some(p) = &self.player {
            p.open_with(&url, &options);
        }
    }

    /// Queues `url` with mpv options for it alone, like `open_with`.
    #[qslot]
    fn enqueue_with(&mut self, url: String, options: String) {
        if let Some(p) = &self.player {
            p.enqueue_with(&url, &options);
        }
    }

    #[qslot]
    fn enqueue(&mut self, url: String) {
        if let Some(p) = &self.player {
            p.enqueue(&url);
        }
    }

    /// Sets an mpv option by name; used to apply settings.
    #[qslot]
    fn set_option(&mut self, name: String, value: String) {
        if name == "speed" {
            self.speed = value.parse().unwrap_or(1.0);
            self.publish();
        }
        if let Some(p) = &self.player {
            p.set_option(&name, &value);
        }
    }

    /// Writes mpv's log to `path` ("" for none): `json` one object per line, otherwise text;
    /// `details` is "Errors only", "Warnings" or "Everything".
    #[qslot]
    fn set_log(&mut self, path: String, json: bool, details: String) {
        let format = if json { vlc2_core::LogFormat::Json } else { vlc2_core::LogFormat::Plain };
        let details = match details.as_str() {
            "Everything" => vlc2_core::LogDetails::Everything,
            "Warnings" => vlc2_core::LogDetails::Warnings,
            _ => vlc2_core::LogDetails::Errors,
        };
        if let Some(p) = &self.player {
            p.set_log(&path, format, details);
        }
    }

    /// Applies the audio effects and the equalizer. `effects` is a JSON object of
    /// `vlc2_core::AudioEffects`' fields in camelCase (missing ones are off or default; `stereoMode`
    /// is "mono", "left", "right" or "reverse", anything else plain stereo; `spatial` is
    /// "headphones", "crossfeed", "speakers" or absent, D-051); `equalizer`
    /// is JSON `[preamp, [[frequency, gain], …]]` in Hz and dB, or empty when it is off.
    #[qslot]
    fn set_audio_filters(&mut self, effects: String, equalizer: String) {
        let effects = serde_json::from_str::<serde_json::Value>(&effects).unwrap_or_default();
        let on = |name: &str| effects.get(name).and_then(serde_json::Value::as_bool).unwrap_or(false);
        let stereo_mode = match effects.get("stereoMode").and_then(serde_json::Value::as_str) {
            Some("mono") => vlc2_core::StereoMode::Mono,
            Some("left") => vlc2_core::StereoMode::Left,
            Some("right") => vlc2_core::StereoMode::Right,
            Some("reverse") => vlc2_core::StereoMode::Reverse,
            _ => vlc2_core::StereoMode::Stereo,
        };
        let effects = vlc2_core::AudioEffects {
            stereo_mode,
            normalize: on("normalize"),
            loudness_target: effects.get("loudnessTarget").and_then(serde_json::Value::as_f64),
            night_mode: on("nightMode"),
            compressor: on("compressor"),
            compressor_params: effects
                .get("compressorParams")
                .and_then(serde_json::Value::as_str)
                .filter(|text| !text.is_empty())
                .map(str::to_owned),
            stereo_widening: on("stereoWidening"),
            karaoke: on("karaoke"),
            chorus: on("chorus"),
            pitch: effects.get("pitch").and_then(serde_json::Value::as_f64).unwrap_or(0.0),
            two_pass: on("twoPass"),
            spatial: match effects.get("spatial").and_then(serde_json::Value::as_str) {
                Some("headphones") => Some(vlc2_core::Spatial::Headphones {
                    sofa: crate::settings::hrtf_file("sofa"),
                    hrir: crate::settings::hrtf_file("wav"),
                }),
                Some("crossfeed") => Some(vlc2_core::Spatial::Crossfeed),
                Some("speakers") => Some(vlc2_core::Spatial::Speakers),
                _ => None,
            },
        };
        let equalizer = serde_json::from_str::<(f64, Vec<(f64, f64)>)>(&equalizer)
            .ok()
            .map(|(preamp, bands)| vlc2_core::Equalizer { preamp, bands });
        self.audio_filters = vlc2_core::audio_filters(&effects, equalizer.as_ref());
        // Said once per pitch asked for, not on every other effect change.
        let unavailable = vlc2_core::pitch_unavailable(&effects, &vlc2_core::has_filter).then_some(effects.pitch);
        if unavailable.is_some() && unavailable != self.pitch_noted {
            self.show_text("Pitch shift unavailable: this FFmpeg has no rubberband".to_owned(), 3000);
        }
        self.pitch_noted = unavailable;
        if let Some(p) = &self.player {
            p.set_option("af", &self.audio_filters);
        }
        self.audio_changed();
    }

    /// "Visualizer" and "Visualization size" (D-052): `name` is "Spectometer" (Figma's
    /// spelling), "Scope", "Spectrum" or "Waveform", anything else none; `size` is
    /// "Small", "Large" or anything else for the window's default.
    #[qslot]
    fn set_visualizer(&mut self, name: String, size: String) {
        let visualizer = match name.as_str() {
            "Spectometer" | "Spectrometer" => Some(vlc2_core::Visualizer::Spectrometer),
            "Scope" => Some(vlc2_core::Visualizer::Scope),
            "Spectrum" => Some(vlc2_core::Visualizer::Spectrum),
            "Waveform" => Some(vlc2_core::Visualizer::Waveform),
            _ => None,
        };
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
        let music = self.music || self.visualizing;
        self.visualizing = music && wanted.is_some();
        self.apply_visualizer();
        if self.music == self.visualizing {
            self.music = !self.visualizing && music;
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
    fn shuffle_queue(&mut self, shuffled: bool) {
        if let Some(p) = &self.player {
            p.shuffle_queue(shuffled);
        }
    }

    #[qslot]
    fn next(&mut self) {
        if let Some(p) = &self.player {
            p.next();
        }
    }

    #[qslot]
    fn previous(&mut self) {
        if let Some(p) = &self.player {
            p.previous();
        }
    }

    #[qslot]
    fn stop(&mut self) {
        if let Some(p) = &self.player {
            p.stop();
        }
    }

    #[qslot]
    fn toggle_pause(&mut self) {
        if let Some(p) = &self.player {
            p.toggle_pause();
        }
    }

    #[qslot]
    fn set_paused(&mut self, paused: bool) {
        if let Some(p) = &self.player {
            p.set_paused(paused);
        }
    }

    #[qslot]
    fn seek(&mut self, seconds: f64) {
        if let Some(p) = &self.player {
            p.seek_to(seconds);
        }
    }

    #[qslot]
    fn seek_by(&mut self, seconds: f64) {
        if let Some(p) = &self.player {
            p.seek_by(seconds);
        }
    }

    #[qslot]
    fn set_volume(&mut self, percent: f64) {
        if let Some(p) = &self.player {
            p.set_volume(percent);
        }
    }

    #[qslot]
    fn set_muted(&mut self, muted: bool) {
        if let Some(p) = &self.player {
            p.set_muted(muted);
        }
    }

    /// Overlay text and Advanced noise reduction. `font` is the bundled face drawtext should use.
    #[qslot]
    fn set_video_extras(&mut self, text: String, place: String, denoise: f64, font: String) {
        self.marquee =
            if vlc2_core::has_filter("drawtext") { marquee_graph(&text, &place, &font) } else { String::new() };
        self.denoise = if vlc2_core::has_filter("hqdn3d") { denoise_graph(denoise) } else { String::new() };
        self.apply_video_filters();
    }

    /// Mirrors the picture: "hflip", "vflip" or "" for none. The filter works on
    /// frames in system memory, so hardware decoding copies its frames back while it is on.
    #[qslot]
    fn set_flip(&mut self, filter: String) {
        self.flip = filter;
        self.apply_video_filters();
    }

    /// "Deinterlacing" (`mode`: Automatic, On, Off) and its "Method" (Automatic is mpv's own choice).
    #[qslot]
    fn set_deinterlace(&mut self, mode: String, method: String) {
        let (option, filter) = deinterlacing(&mode, &method);
        self.deinterlacer = filter;
        if let Some(p) = &self.player {
            p.set_option("deinterlace", option);
        }
        self.apply_video_filters();
    }

    /// Filters need the frames in memory, so hardware decoding copies them back while any is on.
    fn apply_video_filters(&self) {
        let chain = video_filters(&[&self.deinterlacer, &self.flip, &self.marquee, &self.denoise]);
        if let Some(p) = &self.player {
            p.set_option("hwdec", if chain.is_empty() { &self.hwdec } else { "auto-copy" });
            p.set_option("vf", &chain);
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
        if let Some(p) = &self.player {
            p.frame_step(forward);
        }
    }

    /// Switches to the next "audio" or "subtitle" track.
    #[qslot]
    fn cycle_track(&mut self, kind: String) {
        if let Some(p) = &self.player {
            p.cycle_track(if kind == "audio" { TrackKind::Audio } else { TrackKind::Subtitle });
        }
    }

    /// Shows `id` as the second subtitle, or clears it when it is already the second one. A negative id clears it.
    #[qslot]
    fn set_secondary_subtitle(&mut self, id: i64) {
        if let Some(p) = &self.player {
            p.select_secondary_subtitle((id >= 0).then_some(id));
        }
    }

    /// Selects a track by `kind` ("video", "audio", "subtitle"); a negative id turns that kind off.
    #[qslot]
    fn select_track(&mut self, kind: String, id: i64) {
        let kind = match kind.as_str() {
            "video" => TrackKind::Video,
            "audio" => TrackKind::Audio,
            _ => TrackKind::Subtitle,
        };
        if let Some(p) = &self.player {
            p.select_track(kind, (id >= 0).then_some(id));
        }
    }

    /// Adds an audio file (path or `file://` URL) to the playing media's tracks.
    #[qslot]
    fn add_audio(&mut self, url: String) {
        if let Some(p) = &self.player {
            p.add_audio(&crate::paths::local_path(&url));
        }
    }

    /// Loads a subtitle file (path or `file://` URL) and selects it.
    #[qslot]
    fn add_subtitle(&mut self, url: String) {
        if let Some(p) = &self.player {
            p.add_subtitle(&crate::paths::local_path(&url));
        }
    }

    /// Crops the picture's centre to `aspect` (width / height), also for the next files; 0 shows it whole.
    #[qslot]
    fn crop_to(&mut self, aspect: f64) {
        if let Some(p) = &self.player {
            p.crop_to((aspect > 0.0).then_some(aspect));
        }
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
        if let Some(p) = &self.player {
            p.show_statistics(on);
        }
    }

    /// A short message over the picture (shortcut feedback, the file name at start).
    #[qslot]
    fn show_text(&mut self, text: String, milliseconds: i32) {
        if let Some(p) = &self.player {
            p.show_text(&text, std::time::Duration::from_millis(u64::try_from(milliseconds).unwrap_or(0)));
        }
    }

    #[qslot]
    fn set_audio_device(&mut self, name: String) {
        if let Some(p) = &self.player {
            p.set_audio_device(&name);
        }
    }

    /// Applies queued mpv events. Scheduled by the event thread.
    #[qslot]
    fn pump_events(&mut self) {
        let Some((_, rx)) = self.events.clone() else {
            return;
        };
        for message in rx.try_iter() {
            match message {
                Message::Player(event) => self.apply(event),
                Message::Waveform { path, peaks, note } if path == self.path => {
                    self.waveform = serde_json::Value::from(peaks).to_string();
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
                        self.subtitle_cues =
                            serde_json::Value::from_iter(cues.iter().flat_map(|cue| [cue.start, cue.end])).to_string();
                        self.cues_changed();
                    }
                }
            }
        }
    }
}

impl PlayerBridge {
    /// Sends the visualizer graph to mpv, or clears it.
    fn apply_visualizer(&self) {
        let graph = match (self.visualizing, self.visualizer) {
            (true, Some((visualizer, width, height))) => visualizer.graph(width, height).unwrap_or_default(),
            _ => String::new(),
        };
        if let Some(p) = &self.player {
            p.set_graph(&graph, self.position);
        }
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
        let invoker = self.get_qml_method_invoker();
        let events = tx.clone();
        let on_event = move |event| {
            if events.send(Message::Player(event)).is_ok() {
                invoker.invoke_method("pumpEvents");
            }
        };
        self.hwdec = config.hwdec.clone();
        self.speed = 1.0;
        let (commands, invoker) = (tx.clone(), self.get_qml_method_invoker());
        let on_command = move |command| {
            if commands.send(Message::Mpris(command)).is_ok() {
                invoker.invoke_method("pumpEvents");
            }
        };
        match vlc2_desktop::mpris::Mpris::start(None, on_command) {
            Ok(mpris) => self.mpris = Some(mpris),
            Err(err) => tracing::info!("no MPRIS (desktop media controls): {err}"),
        }
        match vlc2_desktop::inhibit::Inhibitor::start(None) {
            Ok(inhibitor) => self.inhibitor = Some(inhibitor),
            Err(err) => tracing::info!("no sleep inhibition: {err}"),
        }
        match Player::new(&config, on_event) {
            Ok(player) => {
                player.set_volume(settings.audio.volume);
                player.set_muted(settings.audio.muted);
                self.player = Some(player);
                self.events = Some((tx, rx));
            }
            Err(err) => {
                tracing::error!("cannot start player: {err}");
                self.error = err.to_string();
                self.media_changed();
            }
        }
    }

    /// Decodes the current file on a worker thread; the result arrives as a `Message::Waveform`.
    fn compute_waveform(&mut self) {
        let Some((tx, _)) = self.events.clone() else {
            return;
        };
        let (path, invoker) = (self.path.clone(), self.get_qml_method_invoker());
        std::thread::spawn(move || match vlc2_core::waveform(&path, WAVEFORM_BARS) {
            Ok(peaks) => {
                if tx.send(Message::Waveform { path, peaks, note: String::new() }).is_ok() {
                    invoker.invoke_method("pumpEvents");
                }
            }
            Err(err) => {
                tracing::warn!("no waveform for {path}: {err}");
                let note = "No waveform: the file could not be read".to_owned();
                if tx.send(Message::Waveform { path, peaks: Vec::new(), note }).is_ok() {
                    invoker.invoke_method("pumpEvents");
                }
            }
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
        let (Some(source), Some((tx, _))) = (wanted, self.events.clone()) else {
            return;
        };
        let invoker = self.get_qml_method_invoker();
        std::thread::spawn(move || {
            let cues = vlc2_core::subtitle_cues(&source.file, source.stream).unwrap_or_else(|err| {
                tracing::warn!("no subtitle cues in {}: {err}", source.file);
                Vec::new()
            });
            if tx.send(Message::Cues { source, cues }).is_ok() {
                invoker.invoke_method("pumpEvents");
            }
        });
    }

    /// Does what the desktop's media controls ask.
    fn obey(&mut self, command: vlc2_desktop::mpris::Command) {
        use vlc2_desktop::mpris::Command;
        match command {
            Command::Play => self.set_paused(false),
            Command::Pause => self.set_paused(true),
            Command::PlayPause => self.toggle_pause(),
            Command::Stop => self.stop(),
            Command::Next => self.next(),
            Command::Previous => self.previous(),
            Command::Seek(offset) => self.seek_by(offset),
            Command::SetPosition(seconds) => self.seek(seconds),
            Command::Volume(level) => self.set_volume(level * 100.0),
            Command::Rate(rate) => self.set_option("speed".into(), rate.to_string()),
            Command::OpenUri(url) => self.open_requested(url),
            Command::Raise => self.raise_requested(),
            Command::Quit => self.quit_requested(),
        }
    }

    /// Tells the desktop's media controls what plays, and keeps the computer awake while it does.
    fn publish(&mut self) {
        let playing = !self.idle && !self.paused && !self.ended;
        let keep = vlc2_desktop::inhibit::Keep {
            awake: playing && !self.sleep_allowed && !self.music && self.video_width > 0,
            running: playing && !self.sleep_allowed,
        };
        if keep != self.kept
            && let Some(inhibitor) = &self.inhibitor
        {
            self.kept = keep;
            inhibitor.set(keep);
        }
        let Some(mpris) = &self.mpris else {
            return;
        };
        let status = if self.idle {
            vlc2_desktop::mpris::Status::Stopped
        } else if self.paused || self.ended {
            vlc2_desktop::mpris::Status::Paused
        } else {
            vlc2_desktop::mpris::Status::Playing
        };
        let loaded = !self.idle;
        let (index, count) = self.queue_place;
        mpris.update(vlc2_desktop::mpris::State {
            status,
            track: self.mpris_track,
            url: if loaded { self.path.clone() } else { String::new() },
            title: if loaded { self.title.clone() } else { String::new() },
            artist: if loaded { self.artist.clone() } else { String::new() },
            length: if loaded { self.duration } else { 0.0 },
            position: self.position,
            volume: self.volume / 100.0,
            rate: self.speed,
            can_go_next: index + 1 < count,
            can_go_previous: index > 0,
        });
    }

    fn apply(&mut self, event: PlayerEvent) {
        tracing::trace!(?event, "player event");
        self.apply_event(event);
        self.publish();
    }

    fn apply_event(&mut self, event: PlayerEvent) {
        match event {
            PlayerEvent::TimePos(t) => {
                // A jump, not playback moving on: MPRIS announces seeks.
                if (t - self.position).abs() > 1.5
                    && let Some(mpris) = &self.mpris
                {
                    mpris.seeked(t);
                }
                self.position = t;
                self.time_changed();
            }
            PlayerEvent::Duration(d) => {
                self.duration = d;
                self.time_changed();
            }
            PlayerEvent::Paused(p) => {
                self.paused = p;
                self.state_changed();
            }
            PlayerEvent::Idle(i) => {
                self.idle = i;
                self.state_changed();
            }
            PlayerEvent::Ended(e) => {
                self.ended = e;
                self.state_changed();
            }
            PlayerEvent::VideoSize { width, height } => {
                self.video_width = width;
                self.video_height = height;
                self.video_size_changed();
            }
            PlayerEvent::Volume(v) => {
                self.volume = v;
                self.audio_changed();
            }
            PlayerEvent::Muted(m) => {
                self.muted = m;
                self.audio_changed();
            }
            PlayerEvent::Title(t) => {
                self.title = t;
                self.media_changed();
            }
            PlayerEvent::Tracks(tracks) => {
                let kind = |kind| match kind {
                    TrackKind::Video => "video",
                    TrackKind::Audio => "audio",
                    TrackKind::Subtitle => "subtitle",
                };
                self.tracks = serde_json::Value::from_iter(tracks.iter().map(|t| {
                    json!({ "id": t.id, "kind": kind(t.kind), "title": t.title, "selected": t.selected, "secondary": t.secondary, "external": t.external })
                }))
                .to_string();
                self.tracks_changed();
                self.subtitle_source =
                    tracks.iter().find(|t| t.kind == TrackKind::Subtitle && t.selected).and_then(|t| {
                        let file = t.file.clone().unwrap_or_else(|| self.path.clone());
                        let source = CueSource { path: self.path.clone(), file, stream: t.stream? };
                        vlc2_core::has_cues(&source.file).then_some(source)
                    });
                self.refresh_cues();
            }
            PlayerEvent::Media(media) => {
                let new_file = media.path != self.path;
                self.path = media.path;
                // A visualizer turns an audio-only file into video, as in VLC 3 (D-052).
                // The graph's own picture makes the restarted file look like video, so the same file stays visualized.
                let visualize = self.visualizer.is_some() && (media.music || (self.visualizing && !new_file));
                if visualize != self.visualizing {
                    self.visualizing = visualize;
                    self.apply_visualizer();
                }
                self.music = media.music && !visualize;
                // mpv sends no size when a graph's picture goes away, so music has none.
                if self.music && self.video_width != 0 {
                    self.video_width = 0;
                    self.video_height = 0;
                    self.video_size_changed();
                }
                self.artist = media.artist.unwrap_or_default();
                if new_file {
                    self.mpris_track += 1;
                    self.scrub_wanted = None;
                    self.show_scrub_picture(String::new());
                    self.waveform.clear();
                    self.waveform_note.clear();
                    if self.music && vlc2_core::has_waveform(&self.path) {
                        self.compute_waveform();
                    } else if self.music {
                        tracing::info!("no waveform for the stream {}", self.path);
                        self.waveform_note = "No waveform for streams".to_owned();
                    }
                }
                self.media_changed();
            }
            PlayerEvent::Chapters(chapters) => {
                self.chapters =
                    serde_json::Value::from_iter(chapters.iter().map(|c| json!({ "title": c.title, "time": c.time })))
                        .to_string();
                self.chapters_changed();
            }
            PlayerEvent::Chapter(index) => {
                self.chapter = index.and_then(|index| i32::try_from(index).ok()).unwrap_or(-1);
                self.chapters_changed();
            }
            PlayerEvent::Queue(entries) => {
                self.queue_place = (entries.iter().position(|entry| entry.current).unwrap_or(0), entries.len());
                self.queue = serde_json::Value::from_iter(entries.iter().map(|entry| {
                    let title = entry.path.rsplit('/').next().unwrap_or(&entry.path);
                    json!({ "path": entry.path, "title": title, "current": entry.current })
                }))
                .to_string();
                self.queue_changed();
            }
            PlayerEvent::AudioDevices(devices) => {
                self.audio_devices = serde_json::Value::from_iter(
                    devices
                        .iter()
                        .map(|d| json!({ "name": d.name, "description": d.description, "selected": d.selected })),
                )
                .to_string();
                self.tracks_changed();
            }
            PlayerEvent::EndFile { error: Some(e) } => {
                self.error = e;
                self.media_changed();
            }
            PlayerEvent::FileLoaded => self.file_loaded(),
            PlayerEvent::EndFile { error: None } | PlayerEvent::Shutdown => {}
        }
    }
}

/// One past the highest number of the `<prefix><digits>.<extension>` files in `folder` and
/// `after`, five digits wide, and that number.
fn numbered_file(folder: &std::path::Path, prefix: &str, extension: &str, after: u64) -> (std::path::PathBuf, u64) {
    let suffix = format!(".{extension}");
    let last = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            name.strip_prefix(prefix)?.strip_suffix(&suffix)?.parse::<u64>().ok()
        })
        .fold(after, u64::max);
    (folder.join(format!("{prefix}{:05}{suffix}", last + 1)), last + 1)
}

/// mpv's `deinterlace` option and a `vf` filter for a mode and method. A chosen method replaces
/// mpv's automatic filter; with mode Automatic it only touches frames marked interlaced.
fn deinterlacing(mode: &str, method: &str) -> (&'static str, String) {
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

/// Deinterlacing first, so the flip sees whole frames, then overlay text and noise reduction.
fn video_filters(parts: &[&str]) -> String {
    parts.iter().copied().filter(|filter| !filter.is_empty()).collect::<Vec<_>>().join(",")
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

/// `notify-send` arguments: the title (or the file name), then the artist when there is one.
fn notification(title: &str, artist: &str, path: &str) -> Vec<String> {
    let name = if title.is_empty() { path.rsplit('/').next().unwrap_or(path) } else { title };
    let mut args = ["--app-name=VLC", "--icon=vlc", "--expire-time=4000", "--"].map(String::from).to_vec();
    args.push(name.to_owned());
    if !artist.is_empty() {
        args.push(artist.to_owned());
    }
    args
}

/// `file://` URL of a cache path, for QML `Image` sources (as the library's thumbnails).
fn file_url(path: &std::path::Path) -> String {
    format!("file://{}", path.display())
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
    fn the_flip_follows_the_deinterlacer() {
        assert_eq!(video_filters(&["", ""]), "");
        assert_eq!(video_filters(&["", "hflip"]), "hflip");
        assert_eq!(video_filters(&["lavfi-yadif=deint=all", "vflip"]), "lavfi-yadif=deint=all,vflip");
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
        assert_eq!(
            video_filters(&["", "hflip", &marquee_graph("Hi", "Bottom", "/f.ttf"), &denoise_graph(0.25)]),
            "hflip,lavfi=[drawtext=fontfile='/f.ttf':text='Hi':fontsize=28:fontcolor=white:x=(w-tw)/2:y=h-th-16],lavfi=[hqdn3d=1.00:1.00:1.00:1.00]"
        );
    }

    #[test]
    fn the_notification_names_the_title_or_the_file() {
        assert_eq!(notification("", "", "/films/Big Buck Bunny.mkv")[4..], ["Big Buck Bunny.mkv"]);
        assert_eq!(notification("Song", "Band", "/m/01.flac")[4..], ["Song", "Band"]);
        // A title starting with a dash stays text after "--".
        assert_eq!(notification("-x", "", "/m/a.mp3")[3..], ["--", "-x"]);
    }

    #[test]
    fn numbered_snapshots_follow_the_highest_number() {
        let dir = tempfile::tempdir().unwrap();
        let name = |prefix, extension, after| numbered_file(dir.path(), prefix, extension, after).0;
        assert_eq!(name("snap-", "png", 0), dir.path().join("snap-00001.png"));
        for name in ["snap-00002.png", "snap-00009.png", "snap-00012.jpg", "other-00050.png", "snap-x.png"] {
            std::fs::write(dir.path().join(name), b"").unwrap();
        }
        assert_eq!(name("snap-", "png", 0), dir.path().join("snap-00010.png"));
        assert_eq!(name("snap-", "jpg", 0), dir.path().join("snap-00013.jpg"));
        // A name handed out but not written yet is not given again.
        assert_eq!(numbered_file(dir.path(), "snap-", "png", 10), (dir.path().join("snap-00011.png"), 11));
        assert_eq!(name("snap-", "png", 3), dir.path().join("snap-00010.png"));
        assert_eq!(
            numbered_file(&dir.path().join("missing"), "snap-", "png", 0).0,
            dir.path().join("missing/snap-00001.png")
        );
    }
}
