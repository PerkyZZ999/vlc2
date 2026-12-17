//! What the player bridge does with mpv's events and the desktop's requests.

use serde_json::json;
use vlc2_core::{PlayerEvent, TrackKind};

use super::{CueSource, PlayerBridge};

impl PlayerBridge {
    /// Does what the desktop's media controls ask.
    pub(super) fn obey(&mut self, command: vlc2_desktop::mpris::Command) {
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
    pub(super) fn publish(&mut self) {
        let playing = !self.idle && !self.paused && !self.ended;
        let keep = vlc2_desktop::inhibit::Keep {
            awake: playing && !self.sleep_allowed && !self.music && self.video_width > 0,
            running: playing && !self.sleep_allowed,
        };
        // The inhibitor acts only when the wish changes.
        if let Some(inhibitor) = &self.inhibitor {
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

    pub(super) fn apply(&mut self, event: PlayerEvent) {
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
                if let Some(recording) = &mut self.recording
                    && recording.source == self.path
                {
                    recording.until = t;
                }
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
                self.tracks = serde_json::Value::from_iter(tracks.iter().map(|t| {
                    json!({ "id": t.id, "kind": t.kind.name(), "title": t.title, "selected": t.selected, "secondary": t.secondary, "external": t.external })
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
                // A recording ends with its file.
                if self.recording.as_ref().is_some_and(|recording| recording.source != self.path) {
                    self.toggle_recording(String::new());
                }
                // The graph's own picture makes the restarted file look like video, so the same file stays audio only.
                self.audio_only = media.music || (self.visualizing && !new_file);
                self.refresh_visualizer(false);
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
                self.audio_devices_changed(devices);
                self.tracks_changed();
            }
            PlayerEvent::EndFile { error: Some(e) } => {
                self.error = e;
                self.media_changed();
            }
            PlayerEvent::FileLoaded => {
                self.reset_ab_loop();
                self.file_loaded();
            }
            PlayerEvent::EndFile { error: None } | PlayerEvent::Shutdown => {}
        }
    }
}
