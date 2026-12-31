fn main() {
    println!("{} {} {}", 300_i32 as u8, -1_i32 as u32, 3.9_f64 as i32);
    println!("{} {}", 1e20 as i32, f64::NAN as u8);
    println!("{:?}", u8::try_from(300_i32));
    println!("{:?}", u32::try_from(-1_i32).is_err());
    println!("{}", i64::from(u32::MAX));
    println!("{}", 16_777_217_i32 as f32);
}
