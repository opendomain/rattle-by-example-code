fn evens(limit: u32) -> impl Iterator<Item = u32> {
    (0..limit).filter(|n| n % 2 == 0)
}

fn join(items: impl Iterator<Item = u32>) -> String {
    items.map(|n| n.to_string()).collect::<Vec<_>>().join(",")
}

fn main() {
    println!("{}", join(evens(9)));
}
