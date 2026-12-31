fn main() {
    let big = 300u32;
    println!("{}", big as u8);
    println!("{}", -1i32 as u32);
    println!("{}", 3.9f64 as u8);
    println!("{}", -1.0f64 as u8); // saturates
    println!("{}", u8::try_from(big).is_err());
}
