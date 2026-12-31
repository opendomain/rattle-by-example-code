fn split(cents: u32) -> (u32, u32) {
    (cents / 100, cents % 100)
}

fn main() {
    let pair = split(1234);
    let (euros, rest) = pair;
    println!("{euros}.{rest} {}", pair.0);
    println!("{:?}", (1, "two", '3'));
}
