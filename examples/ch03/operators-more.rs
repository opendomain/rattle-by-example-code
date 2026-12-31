fn main() {
    let small: u8 = 250;
    let big: u32 = 1000;
    println!("{}", u32::from(small) + big); // widen on purpose

    println!("{:?}", small.checked_add(10));
    println!("{}", small.wrapping_add(10));
    println!("{}", small.saturating_add(10));
    println!("{:?}", small.overflowing_add(10));

    println!("{} {}", i32::MIN, i32::MAX);
    println!("{:?}", i32::MIN.checked_abs()); // the one value with no positive twin
    println!("{} {}", 7_i32.rem_euclid(3), (-7_i32).rem_euclid(3));
    println!("{}", 2u64.pow(20));
    println!("{:08b}", !0b0000_1111u8);
    println!("{}", -16i8 >> 2); // a signed shift keeps the sign
}
