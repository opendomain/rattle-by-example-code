fn takes_byte(b: u8) -> u32 {
    u32::from(b) * 2
}

fn main() {
    println!("{}", takes_byte(100)); // the literal becomes a `u8`
    let big = 3_000_000_000u64;
    println!("{big}");
    println!("{} {}", b'A', b"AB"[1]); // byte literals
    println!("{} {}", i128::MAX, size_of::<char>());
}
