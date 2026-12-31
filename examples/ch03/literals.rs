fn main() {
    println!("{}", 1_000_000u32 + 0xff + 0o17 + 0b1010);
    println!("{}", 5u32.checked_sub(8).is_none());
    println!("{}", -7 / 2); // rounds toward zero
    println!("{}", -7 % 2);
    println!("{}", true && !false);
    println!("{:04b}", 0b0011u8 | 0b0101);
    println!("{}", 1u32 << 5);
}
