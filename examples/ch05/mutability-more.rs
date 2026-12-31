#[derive(Debug)]
struct Counter {
    jobs: u32,
}

fn main() {
    let frozen = Counter { jobs: 1 };
    let mut live = frozen; // moved, now changeable
    live.jobs += 1;
    println!("{live:?}");

    let mut log = Vec::new();
    log.push("opened"); // changing the contents needs `mut` too
    log.push("closed");
    let log = log; // and now it cannot change
    println!("{log:?}");

    let (mut low, high) = (0, 10); // `mut` can go on one name of a pattern
    while low < high {
        low += 4;
    }
    println!("{low} {high}");
}
