//! "Pause when another app uses audio" (D-041): watches the sound server's
//! playback streams with `pactl` (PulseAudio, or PipeWire's Pulse server) and
//! says when another app has played sound for `LONG_ENOUGH`. System and
//! notification sounds do not count. Resuming is left to the user.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// How long another app plays before playback pauses.
pub const LONG_ENOUGH: Duration = Duration::from_secs(2);
/// How often the streams are listed.
const POLL: Duration = Duration::from_millis(400);
/// `media.role` values of short system sounds (event sounds, notifications, screen readers).
const SYSTEM_ROLES: [&str; 4] = ["event", "notification", "a11y", "test"];

/// One playback stream of the sound server.
#[derive(Debug, Clone, PartialEq)]
pub struct Stream {
    pub index: u64,
    pub pid: Option<u32>,
    pub role: Option<String>,
    pub corked: bool,
}

/// The streams in `pactl -f json list sink-inputs` output; nothing for anything else.
pub fn parse(json: &str) -> Vec<Stream> {
    let Ok(serde_json::Value::Array(items)) = serde_json::from_str(json) else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            let property = |name: &str| item["properties"][name].as_str().map(str::to_owned);
            Some(Stream {
                index: item["index"].as_u64()?,
                pid: property("application.process.id").and_then(|pid| pid.parse().ok()),
                role: property("media.role"),
                corked: item["corked"].as_bool().unwrap_or(false),
            })
        })
        .collect()
}

/// Which streams have been playing since when.
#[derive(Debug, Default)]
pub struct Watch {
    since: HashMap<u64, Instant>,
    /// Streams that already paused playback once; they count again after they stop.
    acted: HashSet<u64>,
}

impl Watch {
    /// Takes the streams listed at `now`; true when one of another process has
    /// just played for `LONG_ENOUGH`.
    pub fn update(&mut self, now: Instant, streams: &[Stream], own_pid: u32) -> bool {
        let playing: Vec<u64> = streams
            .iter()
            .filter(|s| !s.corked && s.pid != Some(own_pid))
            .filter(|s| !s.role.as_deref().is_some_and(|role| SYSTEM_ROLES.contains(&role)))
            .map(|s| s.index)
            .collect();
        self.since.retain(|index, _| playing.contains(index));
        self.acted.retain(|index| playing.contains(index));
        let mut pause = false;
        for index in playing {
            let since = *self.since.entry(index).or_insert(now);
            if now.duration_since(since) >= LONG_ENOUGH && self.acted.insert(index) {
                pause = true;
            }
        }
        pause
    }
}

/// Watches on a thread until `stop` is called or another `start` begins; `pause` runs on that thread.
#[derive(Default)]
pub struct Watcher {
    generation: Arc<AtomicU64>,
}

impl Watcher {
    pub fn start(&self, pause: impl Fn() + Send + 'static) {
        let generation = self.generation.clone();
        let mine = generation.fetch_add(1, Ordering::SeqCst) + 1;
        std::thread::spawn(move || {
            let mut watch = Watch::default();
            let own = std::process::id();
            while generation.load(Ordering::SeqCst) == mine {
                let listed = std::process::Command::new("pactl").args(["-f", "json", "list", "sink-inputs"]).output();
                match listed {
                    Ok(out) if out.status.success() => {
                        if watch.update(Instant::now(), &parse(&String::from_utf8_lossy(&out.stdout)), own) {
                            pause();
                        }
                    }
                    Ok(_) | Err(_) => {
                        tracing::warn!("cannot list the sound server's streams (pactl); not watching other apps");
                        return;
                    }
                }
                std::thread::sleep(POLL);
            }
        });
    }

    pub fn stop(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stream(index: u64, pid: u32, role: Option<&str>) -> Stream {
        Stream { index, pid: Some(pid), role: role.map(str::to_owned), corked: false }
    }

    #[test]
    fn reads_pactl_json() {
        let json = r#"[{"index":42,"corked":true,"properties":{"application.process.id":"77","media.role":"music"}},
                       {"index":43,"corked":false,"properties":{}}, {"no":"index"}]"#;
        assert_eq!(
            parse(json),
            [
                Stream { index: 42, pid: Some(77), role: Some("music".into()), corked: true },
                Stream { index: 43, pid: None, role: None, corked: false },
            ]
        );
        assert!(parse("Connection failure").is_empty());
    }

    #[test]
    fn pauses_once_after_two_seconds_of_another_app() {
        let (mut watch, start) = (Watch::default(), Instant::now());
        let at = |ms| start + Duration::from_millis(ms);
        let other = [stream(1, 500, Some("music"))];
        assert!(!watch.update(at(0), &other, 1));
        assert!(!watch.update(at(1900), &other, 1), "not before 2 s");
        assert!(watch.update(at(2000), &other, 1));
        assert!(!watch.update(at(5000), &other, 1), "the same stream pauses only once");
        assert!(!watch.update(at(6000), &[], 1));
        assert!(!watch.update(at(7000), &other, 1), "a new start counts again from zero");
        assert!(watch.update(at(9000), &other, 1));
    }

    #[test]
    fn short_sounds_system_sounds_and_own_streams_do_not_count() {
        let (mut watch, start) = (Watch::default(), Instant::now());
        let at = |ms| start + Duration::from_millis(ms);
        let ignored =
            [stream(1, 500, Some("event")), stream(2, 500, Some("notification")), stream(3, 1, Some("video"))];
        let blip = [stream(4, 500, None)];
        for ms in [0, 1000, 3000, 9000] {
            assert!(!watch.update(at(ms), &ignored, 1));
        }
        assert!(!watch.update(at(10000), &blip, 1));
        assert!(!watch.update(at(11500), &[], 1));
        assert!(!watch.update(at(12500), &blip, 1), "a gap restarts the count");
        let corked = [Stream { corked: true, ..stream(5, 500, None) }];
        assert!(!watch.update(at(13000), &corked, 1));
        assert!(!watch.update(at(16000), &corked, 1), "a paused stream plays nothing");
    }
}
