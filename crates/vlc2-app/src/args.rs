use std::path::PathBuf;
use std::sync::OnceLock;

use clap::Parser;

/// Command-line options. Read by the QML singletons through `get()`.
#[derive(Debug, Parser)]
#[command(name = "vlc2", version, about = "MediaCone media player")]
pub struct Args {
    /// Media files or URLs to play on start, in order.
    pub media: Vec<String>,

    /// Render `--scene` offscreen-style, save a PNG to this path and exit.
    #[arg(long, requires = "scene")]
    pub screenshot: Option<PathBuf>,

    /// Do not show the first-run pages (for tests and scripted starts).
    #[arg(long)]
    pub no_onboarding: bool,

    /// QML scene under `Vlc2/Ui/scenes/` (without `.qml`) shown instead of the app; `Name@variant` passes a variant to it.
    #[arg(long)]
    pub scene: Option<String>,

    /// Background behind `--scene`, as `RRGGBB` (match the Figma export's backdrop).
    #[arg(long, default_value = "000000")]
    pub scene_background: String,

    /// Directory with fixture files for `--scene` (see `tests/visual/fixtures`).
    #[arg(long, requires = "scene")]
    pub fixtures: Option<PathBuf>,

    /// Add this folder to the library and index it. Repeatable.
    #[arg(long, value_name = "DIR")]
    pub add_folder: Vec<PathBuf>,

    /// Use the light theme (default: dark).
    #[arg(long)]
    pub light: bool,

    /// The launch comes from the file manager (the desktop entry); with "Apply to files opened
    /// from the file manager" on, its files go to the open window.
    #[arg(long)]
    pub from_file_manager: bool,

    /// Load QML from this directory instead of the embedded copy (live editing).
    #[arg(long, env = "VLC2_QML_DIR")]
    pub qml_dir: Option<PathBuf>,

    /// Play fullscreen (as VLC 3's --fullscreen).
    #[arg(short = 'f', long)]
    pub fullscreen: bool,

    /// Start the files given at this time, in seconds.
    #[arg(long, value_name = "SECONDS")]
    pub start_time: Option<f64>,

    /// Stop the files given at this time, in seconds.
    #[arg(long, value_name = "SECONDS")]
    pub stop_time: Option<f64>,

    /// Quit once the play queue has played.
    #[arg(long)]
    pub play_and_exit: bool,

    /// Repeat the whole play queue.
    #[arg(short = 'L', long = "loop")]
    pub loop_queue: bool,

    /// Repeat the current file.
    #[arg(short = 'R', long)]
    pub repeat: bool,

    /// Play the queue in random order.
    #[arg(short = 'Z', long)]
    pub random: bool,

    /// Play the files given without sound.
    #[arg(long)]
    pub no_audio: bool,

    /// Play the files given without picture.
    #[arg(long)]
    pub no_video: bool,

    /// Load this subtitle file with the files given.
    #[arg(long, value_name = "FILE")]
    pub sub_file: Option<PathBuf>,
}

impl Args {
    /// mpv options for each file given on the command line (`name=value,...`), from VLC 3's options.
    pub fn file_options(&self) -> String {
        let mut options = Vec::new();
        if let Some(seconds) = self.start_time {
            options.push(format!("start={seconds}"));
        }
        if let Some(seconds) = self.stop_time {
            options.push(format!("end={seconds}"));
        }
        if self.no_audio {
            options.push("aid=no".to_owned());
        }
        if self.no_video {
            options.push("vid=no".to_owned());
        }
        if let Some(file) = &self.sub_file {
            let path = std::fs::canonicalize(file).unwrap_or_else(|_| file.clone()).display().to_string();
            // mpv's %length% quoting keeps commas and equals signs in the path.
            options.push(format!("sub-files=%{}%{path}", path.len()));
        }
        options.join(",")
    }

    /// mpv options for the whole session: -L, -R and -Z.
    pub fn session_options(&self) -> Vec<(&'static str, &'static str)> {
        let mut options = Vec::new();
        if self.loop_queue {
            options.push(("loop-playlist", "inf"));
        }
        if self.repeat {
            options.push(("loop-file", "inf"));
        }
        if self.random {
            options.push(("shuffle", "yes"));
        }
        options
    }
}

static ARGS: OnceLock<Args> = OnceLock::new();

pub fn init(args: Args) -> &'static Args {
    ARGS.get_or_init(|| args)
}

pub fn get() -> &'static Args {
    ARGS.get().expect("args::init not called")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Args {
        Args::parse_from(std::iter::once("vlc2").chain(args.iter().copied()))
    }

    #[test]
    fn vlc3_options_become_mpv_options_for_the_files_given() {
        let args = parse(&["--start-time", "30", "--stop-time=95.5", "--no-audio", "film.mkv"]);
        assert_eq!(args.file_options(), "start=30,end=95.5,aid=no");
        assert_eq!(parse(&["--no-video", "song.flac"]).file_options(), "vid=no");
        assert_eq!(parse(&["film.mkv"]).file_options(), "");
        let quoted = parse(&["--sub-file", "/media/a,b=c.srt", "film.mkv"]).file_options();
        assert_eq!(quoted, "sub-files=%16%/media/a,b=c.srt");
    }

    #[test]
    fn short_flags_set_the_session() {
        let args = parse(&["-f", "-L", "-Z", "--play-and-exit", "a.mkv", "b.mkv"]);
        assert!(args.fullscreen && args.play_and_exit);
        assert_eq!(args.session_options(), [("loop-playlist", "inf"), ("shuffle", "yes")]);
        assert_eq!(parse(&["-R"]).session_options(), [("loop-file", "inf")]);
        assert_eq!(args.media, ["a.mkv", "b.mkv"]);
    }
}
