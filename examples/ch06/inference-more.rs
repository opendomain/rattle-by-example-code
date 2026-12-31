use std::collections::BTreeMap;

fn main() {
    let mut seen = BTreeMap::new(); // key and value types come from `insert`
    for word in "to be or not to be".split(' ') {
        *seen.entry(word).or_insert(0u32) += 1;
    }
    println!("{seen:?}");

    let number = "42".parse::<u8>(); // the "turbofish" says which type
    let other: i64 = "-7".parse().unwrap(); // or annotate the binding
    println!("{number:?} {other}");

    let lengths: Vec<_> = seen.keys().map(|k| k.len()).collect();
    println!("{lengths:?}");
}
