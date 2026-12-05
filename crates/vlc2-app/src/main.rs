//! VLC v2 entry point: parses the command line, registers the Rust QML
//! singletons and the video item, then loads the `Vlc2.Ui` QML module.

mod args;
mod context;
mod fonts;
mod library;
mod motion;
mod notifier;
mod others;
mod paths;
mod player;
mod priority;
mod scrub;
mod settings;
mod single;
mod syslog;

use std::sync::OnceLock;

use clap::Parser;
use qtbridge::QApp;
use tracing_subscriber::Layer;
use vlc2_settings::Settings;

use crate::context::AppContext;
use crate::library::LibraryBridge;
use crate::player::PlayerBridge;
use crate::settings::SettingsBridge;

static UI_RCC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/vlc2_ui.rcc"));
static SETTINGS: OnceLock<Settings> = OnceLock::new();

pub fn settings() -> &'static Settings {
    SETTINGS.get_or_init(|| match Settings::default_path() {
        Some(path) => Settings::load(&path).unwrap_or_default(),
        None => Settings::default(),
    })
}

fn main() {
    // Every control is drawn by the UI itself; without this, Qt's own dialogs (the colour picker)
    // take the desktop's style, and KDE's Breeze style fails on them.
    // SAFETY: no other thread exists yet.
    unsafe { std::env::set_var("QT_QUICK_CONTROLS_STYLE", "Basic") };
    {
        use tracing_subscriber::layer::SubscriberExt;
        use tracing_subscriber::util::SubscriberInitExt;
        let filter = tracing_subscriber::EnvFilter::try_from_env("VLC2_LOG").unwrap_or_else(|_| "info".into());
        tracing_subscriber::registry()
            .with(tracing_subscriber::fmt::layer().with_filter(filter))
            .with(syslog::layer(&settings().values))
            .init();
    }
    let args = args::init(args::Args::parse());
    if args.scene.is_none() && single::start(&settings().values, &args.media, args.from_file_manager) {
        return;
    }

    if args.scene.is_some() {
        // Component scenes contain no video; keep Qt's default renderer.
        vlc2_video::register_types_only();
    } else {
        vlc2_video::register();
    }

    // Before Qt and mpv start their threads, so they all take it.
    priority::apply(settings().values.get(priority::KEY));
    let mut app = QApp::new();
    app.application_name("vlc2")
        .register::<PlayerBridge>()
        .register::<LibraryBridge>()
        .register::<AppContext>()
        .register::<SettingsBridge>();
    let main_url = match &args.qml_dir {
        Some(dir) => {
            let dir = std::fs::canonicalize(dir).expect("--qml-dir does not exist");
            app.add_import_path(&dir.display().to_string());
            format!("file://{}/Vlc2/Ui/Main.qml", dir.display())
        }
        None => {
            assert!(qtbridge::qresource::register_bytes(UI_RCC), "cannot register UI resources");
            app.add_import_path("qrc:/qt/qml");
            "qrc:/qt/qml/Vlc2/Ui/Main.qml".to_owned()
        }
    };
    let code = app.load_qml_from_file(&main_url).run();
    quit_now(code)
}

/// Ends the process without running libc's exit handlers. Qt's render threads are still
/// finishing a frame when `exec` returns, and `exit` would free Qt's statics under them
/// (a QSGRenderThread crash at exit); destroying the engine first crashes in Qt's own window
/// teardown. Everything worth keeping is already written, so only stdio needs flushing.
fn quit_now(code: i32) -> ! {
    use std::io::Write;
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    // SAFETY: fflush(NULL) flushes every C stream; _exit ends the process at once.
    unsafe {
        libc::fflush(std::ptr::null_mut());
        libc::_exit(code)
    }
}
