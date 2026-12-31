use std::collections::{BTreeSet, HashSet};

fn main() {
    let mut seen = HashSet::new();
    for id in [4, 8, 4, 15, 8] {
        if !seen.insert(id) {
            println!("duplicate {id}");
        }
    }
    let a: BTreeSet<u32> = [1, 2, 3].into();
    let b: BTreeSet<u32> = [2, 3, 4].into();
    println!("{:?}", a.difference(&b).collect::<Vec<_>>());
    println!("{:?}", a.symmetric_difference(&b).collect::<Vec<_>>());
    println!("{} {}", a.is_subset(&b), a.contains(&1));
}
