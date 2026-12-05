//! mpv's log, written to a file of its own in plain text or JSON.

use libmpv2::Mpv;

use crate::lock;

/// How the log file is written ("Log format").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    /// `[level][prefix] text`, like mpv's own log.
    Plain,
    /// One JSON object per line.
    Json,
}

/// How much of mpv's messages the log keeps ("Log details").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogDetails {
    Errors,
    Warnings,
    Everything,
}

impl LogDetails {
    /// The Settings choice "Everything" or "Warnings"; anything else ("Errors only") is errors.
    pub fn from_name(name: &str) -> Self {
        match name {
            "Everything" => Self::Everything,
            "Warnings" => Self::Warnings,
            _ => Self::Errors,
        }
    }

    fn level(self) -> &'static std::ffi::CStr {
        match self {
            Self::Errors => c"error",
            Self::Warnings => c"warn",
            Self::Everything => c"debug",
        }
    }
}

impl LogFormat {
    /// One mpv log message as a line of this format.
    fn line(self, prefix: &str, level: &str, text: &str) -> String {
        let text = text.trim_end_matches(['\r', '\n']);
        match self {
            Self::Plain => format!("[{level}][{prefix}] {text}\n"),
            Self::Json => format!("{}\n", serde_json::json!({ "prefix": prefix, "level": level, "text": text })),
        }
    }
}

/// The open log, set from the command thread and written from the event thread.
#[derive(Default)]
pub(crate) struct LogSink(std::sync::Mutex<Option<(std::fs::File, LogFormat)>>);

pub(crate) type Log = std::sync::Arc<LogSink>;

impl LogSink {
    pub(crate) fn write(&self, prefix: &str, level: &str, text: &str) {
        if let Some((file, format)) = lock(&self.0).as_mut() {
            let _ = std::io::Write::write_all(file, format.line(prefix, level, text).as_bytes());
        }
    }

    /// `path` empty stops the log. Otherwise later messages up to `details` are appended there,
    /// whatever `msg-level` the terminal uses.
    pub(crate) fn set(&self, mpv: &Mpv, path: &str, format: LogFormat, details: LogDetails) -> libmpv2::Result<()> {
        let mut slot = lock(&self.0);
        *slot = None;
        request_log_messages(mpv, c"no");
        if path.is_empty() {
            return Ok(());
        }
        match std::fs::OpenOptions::new().create(true).append(true).open(path) {
            Ok(file) => {
                *slot = Some((file, format));
                request_log_messages(mpv, details.level());
            }
            Err(err) => tracing::warn!("log {path}: {err}"),
        }
        Ok(())
    }
}

fn request_log_messages(mpv: &Mpv, level: &std::ffi::CStr) {
    // SAFETY: `level` is a nul-terminated string, and this may run beside `wait_event` on the other thread.
    unsafe {
        libmpv2_sys::mpv_request_log_messages(mpv.ctx.as_ptr(), level.as_ptr());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_names_fall_back() {
        assert_eq!(LogDetails::from_name("Warnings"), LogDetails::Warnings);
        assert_eq!(LogDetails::from_name("Errors only"), LogDetails::Errors);
        assert_eq!(crate::TrackKind::from_name("audio"), crate::TrackKind::Audio);
        assert_eq!(crate::TrackKind::from_name("sub"), crate::TrackKind::Subtitle);
        assert_eq!(crate::StereoMode::from_name("left"), crate::StereoMode::Left);
        assert_eq!(crate::StereoMode::from_name(""), crate::StereoMode::Stereo);
        assert_eq!(crate::Visualizer::from_name("Spectometer"), Some(crate::Visualizer::Spectrometer));
        assert_eq!(crate::Visualizer::from_name("Disabled"), None);
    }

    #[test]
    fn a_json_log_line_is_one_object() {
        let line = LogFormat::Json.line("cplayer", "info", "say \"hi\"\n");
        let value: serde_json::Value = serde_json::from_str(line.trim_end()).unwrap();
        assert_eq!(value["prefix"], "cplayer");
        assert_eq!(value["level"], "info");
        assert_eq!(value["text"], "say \"hi\"");
        assert_eq!(line.chars().filter(|c| *c == '\n').count(), 1);
    }
}
