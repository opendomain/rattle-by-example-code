use std::collections::HashMap;
use std::fmt::{Debug, Display};
use std::hash::Hash;

fn tally<T: Hash + Eq + Ord + Clone>(items: &[T]) -> Vec<(T, usize)> {
    let mut counts = HashMap::new();
    for item in items {
        *counts.entry(item.clone()).or_insert(0) += 1;
    }
    let mut pairs: Vec<_> = counts.into_iter().collect();
    pairs.sort();
    pairs
}

fn show<K: Display, V: Debug>(pairs: &[(K, V)]) {
    for (k, v) in pairs {
        println!("{k} {v:?}");
    }
}

fn main() {
    show(&tally(&["a4", "a3", "a4", "a4"]));
}
