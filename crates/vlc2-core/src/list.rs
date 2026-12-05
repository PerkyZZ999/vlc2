//! Reading mpv's list properties (`track-list`, `playlist`, `chapter-list`, …)
//! one entry field at a time.

use libmpv2::Mpv;

/// One entry of an mpv list property, such as `track-list/3`.
pub(crate) struct Entry<'a> {
    mpv: &'a Mpv,
    prefix: String,
    /// Position of the entry in the list.
    pub index: i64,
}

impl Entry<'_> {
    fn field(&self, key: &str) -> String {
        format!("{}/{key}", self.prefix)
    }

    pub fn text(&self, key: &str) -> Option<String> {
        self.mpv.get_property::<String>(&self.field(key)).ok()
    }

    pub fn flag(&self, key: &str) -> bool {
        self.mpv.get_property::<bool>(&self.field(key)).unwrap_or(false)
    }

    pub fn int(&self, key: &str) -> Option<i64> {
        self.mpv.get_property::<i64>(&self.field(key)).ok()
    }

    pub fn float(&self, key: &str) -> Option<f64> {
        self.mpv.get_property::<f64>(&self.field(key)).ok()
    }
}

/// The entries of the list property `list` that `item` turns into values; it skips an entry by returning `None`.
pub(crate) fn read<T>(mpv: &Mpv, list: &str, item: impl Fn(&Entry<'_>) -> Option<T>) -> Vec<T> {
    let count = mpv.get_property::<i64>(&format!("{list}/count")).unwrap_or(0);
    (0..count).filter_map(|index| item(&Entry { mpv, prefix: format!("{list}/{index}"), index })).collect()
}
