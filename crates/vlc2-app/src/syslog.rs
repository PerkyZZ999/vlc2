//! "Write to the system log" (General settings, developer options): the app's messages also go
//! to syslog (the journal), under the chosen identity and facility. Read once at start, like the
//! process priority, so a change applies after a restart.

use std::collections::BTreeMap;
use std::ffi::{CStr, CString};
use std::fmt::Write as _;

use tracing::Level;
use tracing::field::{Field, Visit};
use tracing_subscriber::Layer;
use tracing_subscriber::filter::LevelFilter;
use vlc2_settings::Value;

const ON: &str = "general/developer-options/write-to-the-system-log";
const DEBUG: &str = "general/developer-options/include-debug-messages-in-the-system-log";
const IDENTITY: &str = "general/developer-options/system-log-identity";
const FACILITY: &str = "general/developer-options/system-log-facility";

/// What the stored values ask for: `None` when the switch is off.
#[derive(Debug, PartialEq)]
struct Config {
    identity: CString,
    facility: libc::c_int,
    level: LevelFilter,
}

fn config(values: &BTreeMap<String, Value>) -> Option<Config> {
    let on = |key| matches!(values.get(key), Some(Value::Bool(true)));
    if !on(ON) {
        return None;
    }
    let text = |key| match values.get(key) {
        Some(Value::Text(text)) => text.trim(),
        _ => "",
    };
    let identity = text(IDENTITY).replace('\0', "");
    let identity = CString::new(if identity.is_empty() { "vlc2".to_owned() } else { identity }).ok()?;
    let facility = match text(FACILITY) {
        "Daemon" => libc::LOG_DAEMON,
        "Local 0" => libc::LOG_LOCAL0,
        "Local 1" => libc::LOG_LOCAL1,
        "Local 2" => libc::LOG_LOCAL2,
        "Local 3" => libc::LOG_LOCAL3,
        "Local 4" => libc::LOG_LOCAL4,
        "Local 5" => libc::LOG_LOCAL5,
        "Local 6" => libc::LOG_LOCAL6,
        "Local 7" => libc::LOG_LOCAL7,
        _ => libc::LOG_USER,
    };
    Some(Config { identity, facility, level: if on(DEBUG) { LevelFilter::DEBUG } else { LevelFilter::INFO } })
}

fn priority(level: Level) -> libc::c_int {
    match level {
        Level::ERROR => libc::LOG_ERR,
        Level::WARN => libc::LOG_WARNING,
        Level::INFO => libc::LOG_INFO,
        _ => libc::LOG_DEBUG,
    }
}

/// A tracing layer that hands each event to `write` as a syslog priority and one line of text.
pub struct Syslog {
    write: fn(libc::c_int, &CStr),
}

/// The layer the settings ask for, already filtered to its level; `None` when it is off.
pub fn layer<S: tracing::Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a>>(
    values: &BTreeMap<String, Value>,
) -> Option<impl Layer<S>> {
    let config = config(values)?;
    // openlog keeps the pointer, so the identity must live as long as the process.
    let identity: &'static CStr = Box::leak(config.identity.into_boxed_c_str());
    // SAFETY: the identity is a valid C string that is never freed.
    unsafe { libc::openlog(identity.as_ptr(), libc::LOG_PID, config.facility) };
    Some(Syslog { write: write_syslog }.with_filter(config.level))
}

fn write_syslog(priority: libc::c_int, line: &CStr) {
    // SAFETY: "%s" takes the one valid C string passed.
    unsafe { libc::syslog(priority, c"%s".as_ptr(), line.as_ptr()) };
}

struct Line(String);

impl Visit for Line {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        let gap = if self.0.is_empty() { "" } else { " " };
        let _ = if field.name() == "message" {
            write!(self.0, "{gap}{value:?}")
        } else {
            write!(self.0, "{gap}{}={value:?}", field.name())
        };
    }
}

impl<S: tracing::Subscriber> Layer<S> for Syslog {
    fn on_event(&self, event: &tracing::Event<'_>, _: tracing_subscriber::layer::Context<'_, S>) {
        let mut fields = Line(String::new());
        event.record(&mut fields);
        let line = format!("{}: {}", event.metadata().target(), fields.0);
        if let Ok(text) = CString::new(line.replace('\0', "")) {
            (self.write)(priority(*event.metadata().level()), &text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use tracing_subscriber::layer::SubscriberExt;

    thread_local! {
        static WRITTEN: RefCell<Vec<(libc::c_int, String)>> = const { RefCell::new(Vec::new()) };
    }

    fn capture(priority: libc::c_int, line: &CStr) {
        WRITTEN.with(|w| w.borrow_mut().push((priority, line.to_string_lossy().into_owned())));
    }

    fn values(pairs: &[(&str, Value)]) -> BTreeMap<String, Value> {
        pairs.iter().map(|(key, value)| ((*key).to_owned(), value.clone())).collect()
    }

    #[test]
    fn off_unless_the_switch_is_on() {
        assert_eq!(config(&BTreeMap::new()), None);
        assert_eq!(config(&values(&[(ON, Value::Bool(false))])), None);
        let plain = config(&values(&[(ON, Value::Bool(true))])).unwrap();
        assert_eq!(
            (plain.identity.to_str().unwrap(), plain.facility, plain.level),
            ("vlc2", libc::LOG_USER, LevelFilter::INFO)
        );
    }

    #[test]
    fn identity_facility_and_debug_follow_the_rows() {
        let chosen = config(&values(&[
            (ON, Value::Bool(true)),
            (DEBUG, Value::Bool(true)),
            (IDENTITY, Value::Text(" my-vlc ".into())),
            (FACILITY, Value::Text("Local 3".into())),
        ]))
        .unwrap();
        assert_eq!(
            (chosen.identity.to_str().unwrap(), chosen.facility, chosen.level),
            ("my-vlc", libc::LOG_LOCAL3, LevelFilter::DEBUG)
        );
    }

    #[test]
    fn events_become_one_line_with_their_priority() {
        let subscriber = tracing_subscriber::registry().with(Syslog { write: capture }.with_filter(LevelFilter::INFO));
        tracing::subscriber::with_default(subscriber, || {
            tracing::warn!(file = "a.mkv", "cannot open");
            tracing::info!("scanned");
            tracing::debug!("hidden");
        });
        let written = WRITTEN.with(|w| w.take());
        assert_eq!(written.len(), 2, "debug stays out at the info level: {written:?}");
        assert_eq!(written[0].0, libc::LOG_WARNING);
        assert!(written[0].1.ends_with("cannot open file=\"a.mkv\""), "{}", written[0].1);
        assert_eq!(written[1].0, libc::LOG_INFO);
    }
}
