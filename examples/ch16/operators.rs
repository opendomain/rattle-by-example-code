use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Cents(u32);

impl Add for Cents {
    type Output = Cents;
    fn add(self, other: Cents) -> Cents {
        Cents(self.0.saturating_add(other.0))
    }
}

fn main() {
    println!("{:?}", Cents(5) + Cents(7));
}
