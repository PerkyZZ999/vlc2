//! Reading mpv's list properties (`track-list`, `playlist`, `chapter-list`, …)
//! in a single JSON property fetch, falling back to per-field reads when needed.

use libmpv2::{GetData, Mpv};
use serde_json::{Map, Value};

/// One entry of an mpv list property, such as `track-list/3`.
pub(crate) struct Entry<'a> {
    mpv: &'a Mpv,
    list: &'a str,
    fields: Option<&'a Map<String, Value>>,
    /// Position of the entry in the list.
    pub index: i64,
}

impl Entry<'_> {
    fn property<T: GetData>(&self, key: &str) -> Option<T> {
        self.mpv.get_property(&format!("{}/{}/{key}", self.list, self.index)).ok()
    }

    pub fn text(&self, key: &str) -> Option<String> {
        match self.fields {
            Some(map) => match map.get(key)? {
                Value::String(s) => Some(s.clone()),
                Value::Number(n) => Some(n.to_string()),
                Value::Bool(b) => Some(if *b { "yes" } else { "no" }.to_owned()),
                _ => None,
            },
            None => self.property(key),
        }
    }

    pub fn flag(&self, key: &str) -> bool {
        match self.fields {
            Some(map) => map.get(key).and_then(Value::as_bool).unwrap_or(false),
            None => self.property(key).unwrap_or(false),
        }
    }

    pub fn int(&self, key: &str) -> Option<i64> {
        match self.fields {
            Some(map) => map.get(key).and_then(Value::as_i64),
            None => self.property(key),
        }
    }

    pub fn float(&self, key: &str) -> Option<f64> {
        // mpv rounds fractional frame rates and chapter times in its JSON output.
        if self.fields.is_some_and(|map| !map.contains_key(key)) {
            return None;
        }
        self.property(key)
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
            .filter_map(|(i, map)| item(&Entry { mpv, list, fields: Some(map), index: i as i64 }))
            .collect();
    }
    let count = mpv.get_property::<i64>(&format!("{list}/count")).unwrap_or(0);
    (0..count).filter_map(|index| item(&Entry { mpv, list, fields: None, index })).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use libmpv2::events::Event;

    #[test]
    fn fractional_frame_rates_keep_the_precision_of_mpvs_numeric_property() {
        let mpv = crate::oneshot::private_mpv(|init| {
            init.set_property("vo", "null")?;
            init.set_property("pause", true)
        })
        .unwrap();
        mpv.command("loadfile", &["av://lavfi:testsrc=size=64x64:rate=30000/1001:duration=1"]).unwrap();
        loop {
            match mpv.wait_event(5.0) {
                Some(Ok(Event::FileLoaded)) => break,
                Some(Ok(Event::EndFile(_) | Event::Shutdown) | Err(_)) | None => panic!("test source did not load"),
                _ => {}
            }
        }
        let fps = mpv.get_property::<f64>("track-list/0/demux-fps").unwrap();
        assert_eq!(read(&mpv, "track-list", |track| track.float("demux-fps")), [fps]);
    }
}
