fn wraps(n: u8) -> u8 {
    n.wrapping_add(1) // defined for every input
}

fn main() {
    println!("{} {}", wraps(1), wraps(u8::MAX));
}
