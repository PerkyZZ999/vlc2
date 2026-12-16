use std::collections::HashMap;

use serde_json::Value;
use vlc2_library::MediaItem;

/// Preserve the first appearance of each folder and the order of its tracks.
/// Streams have no folder header and remain visible when folders collapse.
pub(super) fn tree(items: &[MediaItem], collapsed: &[String], mut row: impl FnMut(&MediaItem) -> Value) -> Value {
    let mut indices = HashMap::new();
    let mut groups = Vec::new();
    for item in items {
        let parent = if item.path.contains("://") { "" } else { item.path.rsplit_once('/').map_or("", |(dir, _)| dir) };
        let index = *indices.entry(parent).or_insert_with(|| {
            groups.push((parent, Vec::new()));
            groups.len() - 1
        });
        groups[index].1.push(item);
    }
    let mut rows = Vec::new();
    for (parent, files) in groups {
        if !parent.is_empty() {
            let mut header = super::folder_json(parent);
            header["header"] = Value::Bool(true);
            rows.push(header);
            if collapsed.iter().any(|path| path == parent) {
                continue;
            }
        }
        rows.extend(files.into_iter().map(&mut row));
    }
    Value::Array(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn groups_nonadjacent_tracks_and_skips_collapsed_rows() {
        let items = ["/z/b", "https://stream", "/a/c", "/z/d"]
            .map(|path| MediaItem { path: path.into(), ..Default::default() });
        let rows = tree(&items, &["/a".into()], |item| json!(item.path));
        assert_eq!(rows[0]["title"], "z");
        assert_eq!(rows[0]["header"], true);
        assert_eq!(rows[1], "/z/b");
        assert_eq!(rows[2], "/z/d");
        assert_eq!(rows[3], "https://stream");
        assert_eq!(rows[4]["path"], "/a");
        assert_eq!(rows.as_array().unwrap().len(), 5);
    }
}
