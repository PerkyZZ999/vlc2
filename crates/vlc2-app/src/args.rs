use std::path::PathBuf;
use std::sync::OnceLock;

use clap::Parser;

/// Command-line options. Read by the QML singletons through `get()`.
#[derive(Debug, Parser)]
#[command(name = "vlc2", version, about = "VLC v2 media player")]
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
}

static ARGS: OnceLock<Args> = OnceLock::new();

pub fn init(args: Args) -> &'static Args {
    ARGS.get_or_init(|| args)
}

pub fn get() -> &'static Args {
    ARGS.get().expect("args::init not called")
}
