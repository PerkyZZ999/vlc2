//! Video output for VLC v2: a C++ `MpvVideoItem` (QQuickFramebufferObject)
//! that draws an mpv player through the mpv OpenGL render API.
//!
//! QML usage (module `Vlc2.Video 1.0`):
//! ```qml
//! MpvVideoItem { mpvHandle: PlayerBridge.handle(); onReady: PlayerBridge.open(url) }
//! ```
//! Media must be loaded only after `ready()`: mpv's render context is created
//! lazily on the render thread and mpv rejects `vo=libmpv` playback without it.

unsafe extern "C" {
    fn vlc2_video_register_types();
    fn vlc2_video_use_opengl();
    fn vlc2_video_qt_version() -> *const std::ffi::c_char;
}

/// Registers `MpvVideoItem` in the `Vlc2.Video` QML module and forces the
/// OpenGL scene graph backend. Call once, before the QML engine is created.
pub fn register() {
    // SAFETY: plain Qt registration calls with no arguments; called on the
    // main thread before any QQuickWindow exists.
    unsafe {
        vlc2_video_use_opengl();
        vlc2_video_register_types();
    }
}

/// Registers the QML type without changing the scene graph backend
/// (screenshot/test scenes that contain no video).
pub fn register_types_only() {
    // SAFETY: see `register`.
    unsafe { vlc2_video_register_types() }
}

/// The version of the Qt libraries the app runs with, e.g. "6.12.0".
pub fn qt_version() -> String {
    // SAFETY: qVersion returns a static, NUL-terminated string.
    unsafe { std::ffi::CStr::from_ptr(vlc2_video_qt_version()) }.to_string_lossy().into_owned()
}
