//! Recordings of local files: a span of the file copied into Matroska without re-encoding.

use std::path::Path;
use std::process::{Command, Stdio};

use crate::{Error, Result};

/// Whether the `ffmpeg` program that `clip` needs is installed.
pub fn can_clip() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Copies the video, audio and subtitle streams of `source` from `from` to `to`
/// seconds into `target` (Matroska). The copy starts at the keyframe at or
/// before `from`. Blocks until done, so call it from a worker thread.
pub fn clip(source: &Path, from: f64, to: f64, target: &Path) -> Result<()> {
    let (from, to) = (from.min(to).max(0.0), from.max(to));
    let output = Command::new("ffmpeg")
        .args(["-nostdin", "-loglevel", "error", "-y", "-ss", &format!("{from:.3}"), "-i"])
        .arg(source)
        .args([
            "-t",
            &format!("{:.3}", to - from),
            "-map",
            "0:v?",
            "-map",
            "0:a?",
            "-map",
            "0:s?",
            "-c",
            "copy",
            "-f",
            "matroska",
        ])
        .arg(target)
        .stdin(Stdio::null())
        .output()?;
    if output.status.success() {
        Ok(())
    } else {
        let _ = std::fs::remove_file(target);
        Err(Error::Clip(String::from_utf8_lossy(&output.stderr).trim().to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn duration(file: &Path) -> f64 {
        let out = Command::new("ffprobe")
            .args(["-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0"])
            .arg(file)
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).trim().parse().unwrap()
    }

    #[test]
    fn a_span_is_copied_with_every_stream() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source.mkv");
        let made = Command::new("ffmpeg")
            .args([
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=s=320x240:d=10",
                "-f",
                "lavfi",
                "-i",
                "sine=d=10",
            ])
            .args(["-g", "10", "-c:v", "libx264", "-c:a", "aac"])
            .arg(&source)
            .status()
            .unwrap();
        assert!(made.success());
        assert!(can_clip());

        let target = dir.path().join("clip.mkv");
        clip(&source, 2.0, 5.0, &target).unwrap();
        let length = duration(&target);
        assert!((2.9..3.8).contains(&length), "clip is {length} s");
        let streams = Command::new("ffprobe")
            .args(["-v", "error", "-show_entries", "stream=codec_type", "-of", "csv=p=0"])
            .arg(&target)
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&streams.stdout).split_whitespace().collect::<Vec<_>>(), ["video", "audio"]);

        // Stopping before the start (after a seek back) records the span between.
        clip(&source, 6.0, 4.0, &target).unwrap();
        assert!((1.9..2.8).contains(&duration(&target)));

        let missing = dir.path().join("missing.mkv");
        assert!(clip(&dir.path().join("nothing.mkv"), 0.0, 1.0, &missing).is_err());
        assert!(!missing.exists());
    }
}
