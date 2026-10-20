//! Pictures for the seek bar's preview ("Show thumbnail while scrubbing").
//!
//! The bar is split into `STEPS` places; each place's picture is made once per
//! file version and kept in the cache. One worker thread makes them, always the
//! newest wanted place first, so a fast drag never queues up stale pictures.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::UNIX_EPOCH;

/// Places along the seek bar that get their own picture.
pub const STEPS: u32 = 100;
/// Width of a preview picture in pixels (the bubble shows it at half size on 2x screens).
const WIDTH: u32 = 320;

/// A wanted picture: the file and its place.
#[derive(Debug, Clone, PartialEq)]
pub struct Wanted {
    pub path: String,
    pub step: u32,
    pub seconds: f64,
    pub target: PathBuf,
}

/// Hands out pictures; `done` runs on the worker for every finished one.
pub struct Worker {
    wanted: Arc<(Mutex<Option<Wanted>>, Condvar)>,
}

impl Worker {
    pub fn start(done: impl Fn(Wanted, bool) + Send + 'static) -> Self {
        let wanted: Arc<(Mutex<Option<Wanted>>, Condvar)> = Arc::default();
        let shared = wanted.clone();
        std::thread::spawn(move || {
            loop {
                let next = {
                    let (slot, ready) = &*shared;
                    let mut slot = ready.wait_while(slot.lock().unwrap(), |slot| slot.is_none()).unwrap();
                    slot.take().unwrap()
                };
                if let Some(dir) = next.target.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                let made = match vlc2_core::scrub_frame(&next.path, next.seconds, &next.target, WIDTH) {
                    Ok(made) => made,
                    Err(err) => {
                        tracing::debug!("no scrub picture of {}: {err}", next.path);
                        false
                    }
                };
                done(next, made);
            }
        });
        Self { wanted }
    }

    /// Replaces whatever was wanted before.
    pub fn want(&self, wanted: Wanted) {
        let (slot, ready) = &*self.wanted;
        *slot.lock().unwrap() = Some(wanted);
        ready.notify_one();
    }
}

/// The place of `fraction` (0..1) along the bar.
pub fn step(fraction: f64) -> u32 {
    (fraction.clamp(0.0, 1.0) * f64::from(STEPS)).round() as u32
}

/// Seconds into a file of `duration` that the picture of `step` shows.
pub fn seconds(step: u32, duration: f64) -> f64 {
    // The very end has no frame to show; stay a little before it.
    (f64::from(step) / f64::from(STEPS) * duration).min((duration - 1.0).max(0.0))
}

/// Cache file of `step`'s picture of the local file `media`; None for streams and missing files.
pub fn picture_path(cache: &Path, media: &Path, step: u32) -> Option<PathBuf> {
    let meta = std::fs::metadata(media).ok()?;
    let modified = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs();
    let key = crate::library::fnv1a(format!("{}\0{}\0{modified}", media.display(), meta.len()).as_bytes());
    Some(cache.join("scrub").join(format!("{key:016x}")).join(format!("{step:03}.jpg")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_cover_the_bar_and_stay_before_the_end() {
        assert_eq!((step(-1.0), step(0.0), step(0.504), step(1.0), step(2.0)), (0, 0, 50, 100, 100));
        assert_eq!(seconds(50, 600.0), 300.0);
        assert_eq!(seconds(100, 600.0), 599.0);
        assert_eq!(seconds(100, 0.5), 0.0);
    }

    #[test]
    fn pictures_are_kept_per_file_version() {
        let dir = tempfile::tempdir().unwrap();
        let media = dir.path().join("a.mkv");
        std::fs::write(&media, b"one").unwrap();
        let first = picture_path(dir.path(), &media, 7).unwrap();
        assert!(first.ends_with("007.jpg"));
        assert_ne!(picture_path(dir.path(), &media, 8).unwrap(), first);
        std::fs::write(&media, b"longer").unwrap();
        assert_ne!(picture_path(dir.path(), &media, 7).unwrap(), first, "a changed file gets new pictures");
        assert_eq!(picture_path(dir.path(), &dir.path().join("gone.mkv"), 7), None);
    }

    #[test]
    fn the_worker_makes_the_newest_wanted_picture() {
        let dir = tempfile::tempdir().unwrap();
        let media = dir.path().join("clip.mkv");
        let made = std::process::Command::new("ffmpeg")
            .args(["-nostdin", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc=duration=4:size=320x180:rate=10"])
            .args(["-c:v", "mpeg4", "-g", "10"])
            .arg(&media)
            .status()
            .unwrap();
        assert!(made.success());
        let (tx, rx) = crossbeam_channel::unbounded();
        let worker = Worker::start(move |wanted, made| {
            let _ = tx.send((wanted.step, made, wanted.target.exists()));
        });
        let target = picture_path(dir.path(), &media, 50).unwrap();
        worker.want(Wanted { path: media.display().to_string(), step: 50, seconds: seconds(50, 4.0), target });
        assert_eq!(rx.recv_timeout(std::time::Duration::from_secs(20)).unwrap(), (50, true, true));
    }
}
