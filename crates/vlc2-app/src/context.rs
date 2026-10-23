use qtbridge::{QmlObject, qobject};

use crate::args;

/// Launches handed over by the listener thread, waiting for the Qt thread.
static HANDED: std::sync::Mutex<Vec<Vec<String>>> = std::sync::Mutex::new(Vec::new());

/// Start-up options exposed to QML as the `AppContext` singleton.
#[derive(Default)]
pub struct AppContext {}

#[qobject(Singleton, ConvertToCamelCase)]
impl AppContext {
    /// Another launch handed these over ("Only allow one VLC window"): a JSON array, maybe empty.
    #[qsignal]
    fn files_handed(&mut self, media: String);

    /// Starts receiving later launches, when this window is the one they go to.
    #[qslot]
    fn listen(&mut self) {
        let Some(listener) = crate::single::take_listener() else {
            return;
        };
        let invoker = self.get_qml_method_invoker();
        std::thread::spawn(move || {
            for stream in listener.incoming().map_while(Result::ok) {
                HANDED.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(crate::single::read(stream));
                invoker.invoke_method("handOver");
            }
        });
    }

    #[qslot]
    fn hand_over(&mut self) {
        let handed = std::mem::take(&mut *HANDED.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
        for media in handed {
            self.files_handed(serde_json::Value::from(media).to_string());
        }
    }

    #[qslot]
    fn start_media(&self) -> Vec<String> {
        args::get().media.clone()
    }

    /// The entries of the XSPF playlist at `url` (a path or `file://` URL) as a JSON array;
    /// any other `url` alone, since mpv reads M3U, PLS and CUE itself.
    #[qslot]
    fn expand_playlist(&self, url: String) -> String {
        let path = std::path::PathBuf::from(crate::paths::local_path(&url));
        let is_xspf = path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("xspf"));
        let entries = is_xspf
            .then(|| std::fs::read_to_string(&path).ok())
            .flatten()
            .and_then(|text| vlc2_library::xspf(&text, path.parent().unwrap_or(&path)))
            .unwrap_or_else(|| vec![url]);
        serde_json::Value::from(entries).to_string()
    }

    /// mpv options for the files given on the command line (`--start-time` and the like).
    #[qslot]
    fn start_options(&self) -> String {
        args::get().file_options()
    }

    /// mpv options of `-L`, `-R` and `-Z`, as a JSON array of `[name, value]`.
    #[qslot]
    fn session_options(&self) -> String {
        serde_json::Value::from_iter(args::get().session_options().into_iter().map(|(name, value)| [name, value]))
            .to_string()
    }

    /// `--fullscreen` was given.
    #[qslot]
    fn start_fullscreen(&self) -> bool {
        args::get().fullscreen
    }

    /// `--play-and-exit` was given.
    #[qslot]
    fn play_and_exit(&self) -> bool {
        args::get().play_and_exit
    }

    /// Folders given with `--add-folder`, as absolute paths.
    #[qslot]
    fn folders_to_add(&self) -> Vec<String> {
        let folders = args::get().add_folder.iter();
        folders.filter_map(|dir| std::fs::canonicalize(dir).ok()).map(|dir| dir.display().to_string()).collect()
    }

    /// Name of the `--scene`; in `Name@variant` only the name.
    #[qslot]
    fn scene(&self) -> String {
        let scene = args::get().scene.as_deref().unwrap_or_default();
        scene.split('@').next().unwrap_or_default().to_owned()
    }

    /// What follows `@` in `--scene Name@variant`: lets one scene file render several Figma frames.
    #[qslot]
    fn scene_variant(&self) -> String {
        let scene = args::get().scene.as_deref().unwrap_or_default();
        scene.split_once('@').map(|(_, variant)| variant.to_owned()).unwrap_or_default()
    }

    #[qslot]
    fn scene_background(&self) -> String {
        format!("#{}", args::get().scene_background.trim_start_matches('#'))
    }

    #[qslot]
    fn screenshot_path(&self) -> String {
        args::get().screenshot.as_ref().map(|p| p.display().to_string()).unwrap_or_default()
    }

    /// URL of a file in the `--fixtures` directory.
    #[qslot]
    fn fixture(&self, name: String) -> String {
        let dir = args::get().fixtures.as_deref().and_then(|dir| std::fs::canonicalize(dir).ok()).unwrap_or_default();
        format!("file://{}", dir.join(name).display())
    }

    /// Contents of a text file in the `--fixtures` directory; empty if it cannot be read.
    #[qslot]
    fn fixture_text(&self, name: String) -> String {
        args::get().fixtures.as_ref().and_then(|dir| std::fs::read_to_string(dir.join(name)).ok()).unwrap_or_default()
    }

    /// URL of a bundled font file (see `fonts`); empty if the fonts could not be unpacked.
    #[qslot]
    fn font_url(&self, name: String) -> String {
        static DIR: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
        let dir = DIR.get_or_init(|| {
            crate::fonts::unpack().inspect_err(|err| tracing::error!("cannot unpack fonts: {err}")).ok()
        });
        dir.as_ref().map(|dir| format!("file://{}", dir.join(name).display())).unwrap_or_default()
    }

    /// Multiplier for UI animation durations; 0 for screenshots, which must not catch one midway.
    #[qslot]
    fn animation_scale(&self) -> f64 {
        if args::get().screenshot.is_some() { 0.0 } else { crate::motion::animation_scale() }
    }

    /// The app's version.
    #[qslot]
    fn version(&self) -> String {
        env!("CARGO_PKG_VERSION").to_owned()
    }

    /// The version of the Qt libraries in use.
    #[qslot]
    fn qt_version(&self) -> String {
        vlc2_video::qt_version()
    }

    #[qslot]
    fn light_theme(&self) -> bool {
        args::get().light
    }

    /// The optical drives udisks reports, as a JSON array of `{device, name}` (VLC 3's "Open Disc").
    #[qslot]
    fn disc_drives(&self) -> String {
        let drives = vlc2_core::disc_drives();
        let drives: Vec<_> = drives.iter().map(|d| serde_json::json!({"device": d.device, "name": d.name})).collect();
        serde_json::Value::from(drives).to_string()
    }

    /// The cameras and audio sources to capture from, as JSON `{video, audio}` arrays of `{id, name}`.
    #[qslot]
    fn capture_devices(&self) -> String {
        let (video, audio) = vlc2_core::capture_devices();
        let list = |devices: Vec<vlc2_core::CaptureDevice>| {
            devices.into_iter().map(|d| serde_json::json!({"id": d.id, "name": d.name})).collect::<Vec<_>>()
        };
        serde_json::json!({"video": list(video), "audio": list(audio)}).to_string()
    }

    /// What plays a capture from camera `video` and audio source `audio` (either may be ""):
    /// JSON `{url, options}`, the options for that file alone.
    #[qslot]
    fn capture_open(&self, video: String, audio: String) -> String {
        let (url, options) = vlc2_core::capture_open(&video, &audio);
        serde_json::json!({"url": url, "options": options}).to_string()
    }

    /// The URL playing the disc in `device`: `kind` 0 is a DVD, 1 a Blu-ray, 2 an audio CD.
    #[qslot]
    fn disc_url(&self, kind: i32, device: String) -> String {
        let kind = match kind {
            1 => vlc2_core::DiscKind::BluRay,
            2 => vlc2_core::DiscKind::AudioCd,
            _ => vlc2_core::DiscKind::Dvd,
        };
        vlc2_core::disc_url(kind, &device)
    }
}
