//! "Process priority" (Performance settings): the app's niceness, from 0 (normal) to 19
//! (other programs first). Raising it back takes privileges the app does not have, so a
//! lower value only takes effect after a restart.

use vlc2_settings::Value;

pub const KEY: &str = "performance/smooth-playback/process-priority";

/// Gives every thread of the app the niceness `value` asks for.
pub fn apply(value: Option<&Value>) {
    let level = level(value);
    // Linux keeps a niceness per thread; new threads take their creator's.
    let threads = std::fs::read_dir("/proc/self/task").into_iter().flatten().flatten();
    for tid in threads.filter_map(|entry| entry.file_name().to_str()?.parse::<libc::id_t>().ok()) {
        // SAFETY: setpriority only reads its arguments.
        if unsafe { libc::setpriority(libc::PRIO_PROCESS, tid, level) } != 0 {
            tracing::warn!("cannot set the priority of thread {tid} to {level}: {}", std::io::Error::last_os_error());
        }
    }
}

/// The niceness of a stored value: a number or the text of the row's field.
fn level(value: Option<&Value>) -> libc::c_int {
    let level = match value {
        Some(Value::Number(number)) => *number,
        Some(Value::Text(text)) => text.trim().parse().unwrap_or(0.0),
        _ => 0.0,
    };
    if level.is_finite() { level.round().clamp(0.0, 19.0) as libc::c_int } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_field_text_is_the_niceness_within_0_to_19() {
        assert_eq!(level(Some(&Value::Text("5".into()))), 5);
        assert_eq!(level(Some(&Value::Text(" 7 ".into()))), 7);
        assert_eq!(level(Some(&Value::Number(12.4))), 12);
        assert_eq!(level(Some(&Value::Text("-10".into()))), 0);
        assert_eq!(level(Some(&Value::Text("40".into()))), 19);
    }

    #[test]
    fn anything_else_is_normal_priority() {
        assert_eq!(level(None), 0);
        assert_eq!(level(Some(&Value::Text("high".into()))), 0);
        assert_eq!(level(Some(&Value::Bool(true))), 0);
        assert_eq!(level(Some(&Value::Number(f64::NAN))), 0);
    }
}
