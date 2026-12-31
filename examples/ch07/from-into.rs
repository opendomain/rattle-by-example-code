struct Cents(u32);

impl From<u32> for Cents {
    fn from(n: u32) -> Self {
        Cents(n)
    }
}

fn main() {
    let a = Cents::from(5);
    let b: Cents = 7.into(); // `Into` comes free with `From`
    println!("{} {}", a.0, b.0);
    println!("{}", u32::from(250u8));
}
