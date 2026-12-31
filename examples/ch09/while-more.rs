fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b); // `b` gets smaller each turn
    }
    a
}

fn main() {
    println!("{}", gcd(1071, 462));
    println!("{}", gcd(7, 0));

    let mut n = 27u64;
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    println!("{steps}");
}
