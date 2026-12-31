fn sum_of_halves(a: u8, b: u8) -> u8 {
    let (left, right) = (a / 2, b / 2);
    debug_assert!(u16::from(left) + u16::from(right) < 256);
    left + right
}

fn main() {
    println!("{}", sum_of_halves(255, 255));
}
