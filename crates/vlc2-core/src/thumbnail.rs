//! Still pictures of media files for the library cards.

use std::path::Path;

use libmpv2::Mpv;
use libmpv2::events::Event;

use crate::{Result, ensure_c_numeric_locale};

/// Writes one JPEG frame of `url`, `width` pixels wide, to `target` and reports
/// whether a picture was produced (audio without cover art has none). The frame
/// is taken a tenth into the file; music files give their cover art. Blocks
/// while a private mpv instance decodes, so call it from a worker thread.
pub fn thumbnail(url: &str, target: &Path, width: u32) -> Result<bool> {
    still(url, target, &Still { start: "10%".to_owned(), width: Some(width), format: "jpg", exact: false })
}

/// Writes a small JPEG, `width` pixels wide, of `url` near `seconds` to `target`
/// for the seek bar's preview, and reports whether a picture was produced. Takes
/// the keyframe before `seconds`, which is fast and close enough while scrubbing.
/// Blocks like `thumbnail`.
pub fn scrub_frame(url: &str, seconds: f64, target: &Path, width: u32) -> Result<bool> {
    still(url, target, &Still { start: format!("{seconds:.3}"), width: Some(width), format: "jpg", exact: false })
}

/// Writes the frame of `url` shown at `seconds`, at the video's own size, to
/// `target` (PNG, JPEG or WebP by its extension; PNG otherwise) and reports
/// whether a picture was produced. Decodes in software, so it also works while
/// the player's frames stay on the GPU. Blocks like `thumbnail`.
pub fn frame(url: &str, seconds: f64, target: &Path) -> Result<bool> {
    let format = match target.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).as_deref() {
        Some("jpg" | "jpeg") => "jpg",
        Some("webp") => "webp",
        _ => "png",
    };
    still(url, target, &Still { start: format!("{seconds:.3}"), width: None, format, exact: true })
}

/// What `render` takes from a file.
struct Still {
    /// mpv `start` value.
    start: String,
    /// Scaled to this width, or the video's own size.
    width: Option<u32>,
    /// mpv `vo-image-format`.
    format: &'static str,
    /// Seek to the exact frame, not the keyframe before it.
    exact: bool,
}

fn still(url: &str, target: &Path, still: &Still) -> Result<bool> {
    let scratch = tempdir(target)?;
    let frame = scratch.join(format!("00000001.{}", still.format));
    render(url, &scratch, still)?;
    let produced = frame.exists();
    if produced {
        std::fs::rename(&frame, target)?;
    }
    std::fs::remove_dir_all(&scratch)?;
    Ok(produced)
}

/// A fresh directory next to `target` for mpv's numbered output file.
fn tempdir(target: &Path) -> std::io::Result<std::path::PathBuf> {
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    let dir = target.with_file_name(format!(".{name}.{}.part", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn render(url: &str, outdir: &Path, still: &Still) -> Result<()> {
    ensure_c_numeric_locale();
    let mpv = Mpv::with_initializer(|init| {
        init.set_property("vo", "image")?;
        init.set_property("vo-image-format", still.format)?;
        init.set_property("vo-image-jpeg-quality", 85i64)?;
        init.set_property("vo-image-outdir", outdir.to_string_lossy().as_ref())?;
        if let Some(width) = still.width {
            init.set_property("vf", format!("scale={width}:-2").as_str())?;
        }
        init.set_property("frames", 1i64)?;
        init.set_property("start", still.start.as_str())?;
        init.set_property("hr-seek", if still.exact { "yes" } else { "no" })?;
        init.set_property("ao", "null")?;
        init.set_property("aid", "no")?;
        init.set_property("sid", "no")?;
        init.set_property("hwdec", "no")?;
        init.set_property("audio-display", "embedded-first")?;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("vlc2-thumb-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn video_gives_a_jpeg_of_the_requested_width() {
        let dir = scratch("video");
        let target = dir.join("thumb.jpg");
        assert!(thumbnail("av://lavfi:testsrc=duration=5:size=1280x720:rate=25", &target, 320).unwrap());
        let bytes = std::fs::read(&target).unwrap();
        assert_eq!(bytes[..2], [0xFF, 0xD8], "not a JPEG");
        // SOF0 marker: FF C0, length, precision, height, width (big endian).
        let sof = bytes.windows(2).position(|w| w == [0xFF, 0xC0]).unwrap();
        let size = |at: usize| u16::from_be_bytes([bytes[sof + at], bytes[sof + at + 1]]);
        assert_eq!((size(7), size(5)), (320, 180));
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "scratch files left behind");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn scrub_frames_are_small_and_follow_the_time() {
        let dir = scratch("scrub");
        // A real file: lavfi sources cannot seek without decoding from the start.
        let file = dir.join("clip.mkv");
        let made = std::process::Command::new("ffmpeg")
            .args(["-nostdin", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc=duration=20:size=640x360:rate=10"])
            .args(["-c:v", "mpeg4", "-g", "10"])
            .arg(&file)
            .status()
            .unwrap();
        assert!(made.success());
        let source = file.to_str().unwrap();
        let (early, late) = (dir.join("early.jpg"), dir.join("late.jpg"));
        assert!(scrub_frame(source, 1.0, &early, 160).unwrap());
        assert!(scrub_frame(source, 15.0, &late, 160).unwrap());
        let bytes = std::fs::read(&late).unwrap();
        let sof = bytes.windows(2).position(|w| w == [0xFF, 0xC0]).unwrap();
        let size = |at: usize| u16::from_be_bytes([bytes[sof + at], bytes[sof + at + 1]]);
        assert_eq!((size(7), size(5)), (160, 90));
        assert_ne!(std::fs::read(&early).unwrap(), bytes, "another time gives another picture");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn frame_is_full_size_and_taken_where_asked() {
        let dir = scratch("frame");
        let target = dir.join("shot.png");
        assert!(frame("av://lavfi:testsrc=duration=5:size=640x360:rate=10", 2.0, &target).unwrap());
        let bytes = std::fs::read(&target).unwrap();
        assert_eq!(bytes[1..4], *b"PNG");
        // IHDR: width and height, big endian, at bytes 16 and 20.
        let size = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
        assert_eq!((size(16), size(20)), (640, 360));
        let early = dir.join("early.png");
        assert!(frame("av://lavfi:testsrc=duration=5:size=640x360:rate=10", 0.0, &early).unwrap());
        assert_ne!(std::fs::read(&early).unwrap(), bytes, "a different time gives a different frame");
        let jpeg = dir.join("shot.JPG");
        assert!(frame("av://lavfi:testsrc=duration=5:size=640x360:rate=10", 1.0, &jpeg).unwrap());
        assert_eq!(std::fs::read(&jpeg).unwrap()[..2], [0xFF, 0xD8], "the extension picks the format");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 3, "scratch files left behind");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_picture_file_gives_its_own_thumbnail() {
        let dir = tempfile::tempdir().unwrap();
        let cover = dir.path().join("cover.jpg");
        assert!(frame("av://lavfi:testsrc=duration=5:size=640x640:rate=10", 1.0, &cover).unwrap());
        assert!(thumbnail(&cover.display().to_string(), &dir.path().join("t.jpg"), 320).unwrap());
    }

    #[test]
    fn audio_without_cover_and_missing_files_give_none() {
        let dir = scratch("none");
        assert!(!thumbnail("av://lavfi:sine=duration=2", &dir.join("a.jpg"), 320).unwrap());
        assert!(!thumbnail("/nonexistent/film.mkv", &dir.join("b.jpg"), 320).unwrap());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
