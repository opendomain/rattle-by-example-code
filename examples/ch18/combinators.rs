fn parse(text: &str) -> Option<u32> {
    text.trim().parse().ok()
}

fn main() {
    println!("{:?}", parse("4").map(|n| n * 10));
    println!("{:?}", parse("4").and_then(|n| n.checked_sub(5)));
    println!("{}", parse("x").unwrap_or(1));
    println!("{}", parse("x").unwrap_or_else(|| 2));
    println!("{}", parse("x").unwrap_or_default());
    let mut cache = None;
    println!("{}", cache.get_or_insert_with(|| 7));
}
