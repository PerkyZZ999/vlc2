use qtbridge::qobject;

use crate::args;

/// Start-up options exposed to QML as the `AppContext` singleton.
#[derive(Default)]
pub struct AppContext {}

#[qobject(Singleton, ConvertToCamelCase)]
impl AppContext {
    #[qslot]
    fn start_media(&self) -> Vec<String> {
        args::get().media.clone()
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
}
