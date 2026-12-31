fn build() -> Vec<u32> {
    let mut prices = vec![30, 10, 20];
    prices.sort();
    prices.dedup();
    prices // returned by value; the caller decides whether it may change
}

fn main() {
    let prices = build();
    println!("{prices:?}");
    let mut editable = prices;
    editable.push(40);
    println!("{editable:?}");
}
