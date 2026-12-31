use std::fmt;

struct Money(u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

struct Bill(Vec<Money>);

impl fmt::Display for Bill {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (n, item) in self.0.iter().enumerate() {
            writeln!(f, "{}: {item}", n + 1)?; // `?` stops at the first write error
        }
        Ok(())
    }
}

fn main() {
    println!("total {}", Money(1234));
    print!("{}", Bill(vec![Money(5), Money(250)]));
}
