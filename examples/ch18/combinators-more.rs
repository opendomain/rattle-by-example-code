fn half(n: u32) -> Option<u32> {
    (n % 2 == 0).then_some(n / 2)
}

fn main() {
    for start in [Some(12), Some(7), None] {
        let mapped = start.map(half);
        let chained = start.and_then(half);
        let filtered = start.filter(|&n| n > 10);
        println!("{start:?}: {mapped:?} {chained:?} {filtered:?}");
    }
    println!("{:?}", half(8).and_then(half).and_then(half));
}
