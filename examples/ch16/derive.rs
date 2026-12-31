#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Cents(u32);

fn main() {
    let (a, b) = (Cents(1), Cents(2));
    println!("{} {} {:?}", a == b, a < b, a);
}
