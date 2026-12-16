//! Stable queue ordering. Positions identify entries even when paths repeat.
use std::cmp::Ordering;

#[derive(serde::Deserialize)]
pub(super) struct Entry {
    path: String,
    title: String,
    #[serde(default)]
    duration: f64,
}

fn natural(mut a: &str, mut b: &str) -> Ordering {
    while !a.is_empty() && !b.is_empty() {
        let digits = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
        let (na, nb) = (digits(a), digits(b));
        let order = if na > 0 && nb > 0 {
            // Compare digit runs without rounding long episode numbers.
            let left = a[..na].trim_start_matches('0');
            let right = b[..nb].trim_start_matches('0');
            a = &a[na..];
            b = &b[nb..];
            left.len().cmp(&right.len()).then_with(|| left.cmp(right))
        } else {
            let (left, right) = (a.as_bytes()[0], b.as_bytes()[0]);
            if left != right {
                return left.cmp(&right);
            }
            let (left, right) = (a.chars().next().unwrap(), b.chars().next().unwrap());
            a = &a[left.len_utf8()..];
            b = &b[right.len_utf8()..];
            left.cmp(&right)
        };
        if !order.is_eq() {
            return order;
        }
    }
    a.len().cmp(&b.len())
}

pub(super) fn moves(entries: &[Entry], order: &str) -> Vec<(usize, usize)> {
    let mut current: Vec<_> = (0..entries.len()).collect();
    let mut target = current.clone();
    match order {
        "length" => target.sort_by_key(|&i| {
            let seconds = entries[i].duration;
            if seconds > 0.0 { seconds.to_bits() } else { u64::MAX }
        }),
        "title" | "title-desc" | "folder" => {
            let keys: Vec<_> = entries
                .iter()
                .map(|entry| if order == "folder" { &entry.path } else { &entry.title })
                .map(|text| text.to_lowercase())
                .collect();
            target.sort_by(|&i, &j| {
                let order_by_key = natural(&keys[i], &keys[j]);
                if order == "title-desc" { order_by_key.reverse() } else { order_by_key }
            });
        }
        _ => return Vec::new(),
    }
    let mut result = Vec::new();
    for (to, index) in target.into_iter().enumerate() {
        if current[to] != index {
            let from = to + current[to..].iter().position(|&id| id == index).expect("permutation of queue indices");
            current[to..=from].rotate_right(1);
            result.push((from, to));
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(path: &str, title: &str, duration: f64) -> Entry {
        Entry { path: path.into(), title: title.into(), duration }
    }

    fn replay(queue: &[Entry], order: &str) -> Vec<usize> {
        let mut ids: Vec<_> = (0..queue.len()).collect();
        for (from, to) in moves(queue, order) {
            let item = ids.remove(from);
            ids.insert(to, item);
        }
        ids
    }

    #[test]
    fn natural_order_preserves_ties_in_both_directions() {
        let queue =
            [entry("b", "Ep 10", 0.), entry("a", "ep 2", 300.), entry("d", "Ep 02", 120.), entry("c", "ep 1", 0.)];
        assert_eq!(replay(&queue, "title"), [3, 1, 2, 0]);
        assert_eq!(replay(&queue, "title-desc"), [0, 1, 2, 3]);
        assert_eq!(replay(&queue, "length"), [2, 1, 0, 3]);
        assert_eq!(replay(&queue, "folder"), [1, 0, 3, 2]);
        assert!(moves(&queue, "title-desc").is_empty());
        assert!(moves(&[], "title").is_empty());
    }

    #[test]
    fn identical_paths_remain_distinct_and_long_numbers_do_not_overflow() {
        let queue = [entry("x", "Épisode 10000000000000000001", 0.), entry("x", "épisode 10000000000000000000", 0.)];
        assert_eq!(moves(&queue, "title"), [(1, 0)]);
        assert!(moves(&queue, "folder").is_empty());
    }
}
