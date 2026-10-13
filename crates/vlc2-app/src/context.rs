use qtbridge::qobject;

use crate::args;

/// Start-up options exposed to QML as the `AppContext` singleton.
#[derive(Default)]
pub struct AppContext {}

#[qobject(Singleton, ConvertToCamelCase)]
impl AppContext {
    #[qslot]
    fn start_media(&self) -> String {
        args::get().media.clone().unwrap_or_default()
    }

    #[qslot]
    fn scene(&self) -> String {
        args::get().scene.clone().unwrap_or_default()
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

    /// Key sequence for a `vlc2_settings::Shortcuts` action; empty if unknown.
    #[qslot]
    fn shortcut(&self, action: String) -> String {
        crate::settings().shortcuts.get(&action).unwrap_or_default().to_owned()
    }

    #[qslot]
    fn light_theme(&self) -> bool {
        args::get().light
    }
}
