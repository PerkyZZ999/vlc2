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
    let scratch = tempdir(target)?;
    let frame = scratch.join("00000001.jpg");
    render(url, &scratch, width)?;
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

fn render(url: &str, outdir: &Path, width: u32) -> Result<()> {
    ensure_c_numeric_locale();
    let mpv = Mpv::with_initializer(|init| {
        init.set_property("vo", "image")?;
        init.set_property("vo-image-format", "jpg")?;
        init.set_property("vo-image-jpeg-quality", 85i64)?;
        init.set_property("vo-image-outdir", outdir.to_string_lossy().as_ref())?;
        init.set_property("vf", format!("scale={width}:-2").as_str())?;
        init.set_property("frames", 1i64)?;
        init.set_property("start", "10%")?;
        init.set_property("hr-seek", "no")?;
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
    fn audio_without_cover_and_missing_files_give_none() {
        let dir = scratch("none");
        assert!(!thumbnail("av://lavfi:sine=duration=2", &dir.join("a.jpg"), 320).unwrap());
        assert!(!thumbnail("/nonexistent/film.mkv", &dir.join("b.jpg"), 320).unwrap());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
