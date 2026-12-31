#[allow(dead_code)]
fn unused() {}

#[must_use]
fn total() -> u32 {
    4
}

fn main() {
    println!("{}", total());
}
