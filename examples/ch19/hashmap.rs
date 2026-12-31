use std::collections::HashMap;

fn main() {
    let mut balance = HashMap::new();
    balance.insert("ada", 20);
    balance.insert("bo", 5);
    *balance.entry("ada").or_insert(0) += 1;
    let mut names: Vec<_> = balance.iter().collect();
    names.sort(); // a HashMap has no order of its own
    println!("{names:?}");
}
