//! Reading mpv's list properties (`track-list`, `playlist`, `chapter-list`, …)
//! in a single JSON property fetch, falling back to per-field reads when needed.

use libmpv2::Mpv;
use serde_json::{Map, Value};

/// One entry of an mpv list property, such as `track-list/3`.
pub(crate) struct Entry<'a> {
    source: Source<'a>,
    /// Position of the entry in the list.
    pub index: i64,
}

enum Source<'a> {
    Json(&'a Map<String, Value>),
    Property { mpv: &'a Mpv, prefix: String },
}

impl Entry<'_> {
    pub fn text(&self, key: &str) -> Option<String> {
        match &self.source {
            Source::Json(map) => match map.get(key)? {
                Value::String(s) => Some(s.clone()),
                Value::Number(n) => Some(n.to_string()),
                Value::Bool(b) => Some(if *b { "yes" } else { "no" }.to_owned()),
                _ => None,
            },
            Source::Property { mpv, prefix } => mpv.get_property::<String>(&format!("{prefix}/{key}")).ok(),
        }
    }

    pub fn flag(&self, key: &str) -> bool {
        match &self.source {
            Source::Json(map) => map.get(key).and_then(Value::as_bool).unwrap_or(false),
            Source::Property { mpv, prefix } => mpv.get_property::<bool>(&format!("{prefix}/{key}")).unwrap_or(false),
        }
    }

    pub fn int(&self, key: &str) -> Option<i64> {
        match &self.source {
            Source::Json(map) => map.get(key).and_then(Value::as_i64),
            Source::Property { mpv, prefix } => mpv.get_property::<i64>(&format!("{prefix}/{key}")).ok(),
        }
    }

    pub fn float(&self, key: &str) -> Option<f64> {
        match &self.source {
            Source::Json(map) => map.get(key).and_then(Value::as_f64),
            Source::Property { mpv, prefix } => mpv.get_property::<f64>(&format!("{prefix}/{key}")).ok(),
        }
    }
}

/// The entries of the list property `list` that `item` turns into values; it skips an entry by returning `None`.
pub(crate) fn read<T>(mpv: &Mpv, list: &str, item: impl Fn(&Entry<'_>) -> Option<T>) -> Vec<T> {
    if let Ok(json) = mpv.get_property::<String>(list)
        && let Ok(entries) = serde_json::from_str::<Vec<Map<String, Value>>>(&json)
    {
        return entries
            .iter()
            .enumerate()
            .filter_map(|(i, map)| item(&Entry { source: Source::Json(map), index: i as i64 }))
            .collect();
    }
    let count = mpv.get_property::<i64>(&format!("{list}/count")).unwrap_or(0);
    (0..count)
        .filter_map(|index| item(&Entry { source: Source::Property { mpv, prefix: format!("{list}/{index}") }, index }))
        .collect()
}
