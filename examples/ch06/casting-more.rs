fn main() {
    let wide: i32 = -129;
    println!("{}", wide as i8); // keeps the low eight bits
    println!("{}", wide as u8);
    println!("{:?}", i8::try_from(wide));
    println!("{}", u64::from(u32::MAX) + 1);
    println!("{}", 'A' as u32);
    println!("{}", 66u8 as char);
    println!("{:?}", char::from_u32(0xD800)); // not a character
    println!("{}", true as u8);
    println!("{}", 1e10 as i32); // floats saturate
    println!("{}", f64::from(3u8) / 2.0);
}
