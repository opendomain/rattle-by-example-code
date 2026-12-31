use std::collections::BTreeMap;
use std::fmt::Display;
use std::hash::Hash;

/// Group items by a key that the caller computes.
fn group_by<I, K, F>(items: I, key: F) -> BTreeMap<K, Vec<I::Item>>
where
    I: IntoIterator,
    K: Ord,
    F: Fn(&I::Item) -> K,
{
    let mut groups = BTreeMap::new();
    for item in items {
        groups.entry(key(&item)).or_insert_with(Vec::new).push(item);
    }
    groups
}

/// The most frequent value, the smallest if several tie.
fn mode<T>(values: &[T]) -> Option<&T>
where
    T: Ord + Hash,
{
    let counts = group_by(values, |v| *v);
    counts.into_values().rev().max_by_key(Vec::len)?.first().copied()
}

fn render<K: Display, V: Display>(groups: &BTreeMap<K, Vec<V>>) -> String {
    groups
        .iter()
        .map(|(k, v)| {
            let list: Vec<String> = v.iter().map(ToString::to_string).collect();
            format!("{k}: {}", list.join(" "))
        })
        .collect::<Vec<_>>()
        .join("; ")
}

fn main() {
    let words = ["poster", "pad", "menu", "badge", "mug"];
    println!("{}", render(&group_by(words, |w| w.chars().next().unwrap_or('?'))));
    println!("{}", render(&group_by(1..=10, |n| n % 3)));
    println!("{:?}", mode(&[3, 1, 3, 2, 1]));
    println!("{:?}", mode::<u8>(&[]));
}
