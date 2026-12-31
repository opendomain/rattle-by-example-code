use std::collections::{BTreeMap, HashMap};

fn main() {
    let mut pages: HashMap<String, u32> = HashMap::new();
    for line in ["ada 3", "bo 1", "ada 2"] {
        if let Some((name, n)) = line.split_once(' ') {
            *pages.entry(name.to_string()).or_default() += n.parse().unwrap_or(0);
        }
    }
    println!("{:?} {:?}", pages.get("ada"), pages.get("zed"));
    println!("{}", pages.contains_key("bo"));
    println!("{:?}", pages.remove("bo"));
    pages.insert("cy".into(), 7);

    // A BTreeMap keeps its keys sorted, so it prints the same way every time.
    let sorted: BTreeMap<_, _> = pages.into_iter().collect();
    println!("{sorted:?}");
}
