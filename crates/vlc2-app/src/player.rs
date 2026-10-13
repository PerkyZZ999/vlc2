use crossbeam_channel::{Receiver, unbounded};
use qtbridge::{QmlObject, qobject};
use serde_json::json;
use vlc2_core::{Player, PlayerConfig, PlayerEvent, TrackKind};

/// The playback engine as the `PlayerBridge` QML singleton.
///
/// mpv events arrive on the core's event thread; they are queued on a channel
/// and drained on the Qt thread by `pumpEvents`, which the event thread
/// schedules through a `QmlMethodInvoker`.
#[derive(Default)]
pub struct PlayerBridge {
    player: Option<Player>,
    events: Option<Receiver<PlayerEvent>>,
    position: f64,
    duration: f64,
    paused: bool,
    idle: bool,
    volume: f64,
    muted: bool,
    title: String,
    error: String,
    /// JSON array of `{ id, kind: "video" | "audio" | "subtitle", title, selected, external }`.
    tracks: String,
    /// JSON array of `{ name, description, selected }`.
    audio_devices: String,
}

#[qobject(Singleton, ConvertToCamelCase)]
impl PlayerBridge {
    qproperty!("position", Member = position, Notify = time_changed);
    qproperty!("duration", Member = duration, Notify = time_changed);
    qproperty!("paused", Member = paused, Notify = state_changed);
    qproperty!("idle", Member = idle, Notify = state_changed);
    qproperty!("volume", Member = volume, Notify = audio_changed);
    qproperty!("muted", Member = muted, Notify = audio_changed);
    qproperty!("title", Member = title, Notify = media_changed);
    qproperty!("error", Member = error, Notify = media_changed);
    qproperty!("tracks", Member = tracks, Notify = tracks_changed);
    qproperty!("audioDevices", Member = audio_devices, Notify = tracks_changed);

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

    #[qslot]
    fn enqueue(&mut self, url: String) {
        if let Some(p) = &self.player {
            p.enqueue(&url);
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

    /// Loads a subtitle file (path or `file://` URL) and selects it.
    #[qslot]
    fn add_subtitle(&mut self, url: String) {
        if let Some(p) = &self.player {
            p.add_subtitle(url.strip_prefix("file://").unwrap_or(&url));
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
        let Some(rx) = self.events.clone() else {
            return;
        };
        for event in rx.try_iter() {
            self.apply(event);
        }
    }
}

impl PlayerBridge {
    fn start(&mut self) {
        let settings = crate::settings();
        let config = PlayerConfig {
            hwdec: std::env::var("VLC2_HWDEC").unwrap_or_else(|_| settings.playback.hwdec.clone()),
            ipc_server: std::env::var("VLC2_MPV_IPC").ok(),
            ..PlayerConfig::default()
        };
        let (tx, rx) = unbounded();
        let invoker = self.get_qml_method_invoker();
        let on_event = move |event| {
            if tx.send(event).is_ok() {
                invoker.invoke_method("pumpEvents");
            }
        };
        match Player::new(&config, on_event) {
            Ok(player) => {
                player.set_volume(settings.audio.volume);
                player.set_muted(settings.audio.muted);
                self.player = Some(player);
                self.events = Some(rx);
            }
            Err(err) => {
                tracing::error!("cannot start player: {err}");
                self.error = err.to_string();
                self.media_changed();
            }
        }
    }

    fn apply(&mut self, event: PlayerEvent) {
        tracing::trace!(?event, "player event");
        match event {
            PlayerEvent::TimePos(t) => {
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
                    json!({ "id": t.id, "kind": kind(t.kind), "title": t.title, "selected": t.selected, "external": t.external })
                }))
                .to_string();
                self.tracks_changed();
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
            PlayerEvent::FileLoaded | PlayerEvent::EndFile { error: None } | PlayerEvent::Shutdown => {}
        }
    }
}
