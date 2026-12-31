//! A receipt printer built from `Display` implementations.

use std::fmt;

/// Money is kept in cents, never in a float.
#[derive(Debug, Clone, Copy)]
struct Cents(u64);

impl fmt::Display for Cents {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = format!("{}.{:02}", self.0 / 100, self.0 % 100);
        f.pad(&text) // so that {:>8} works
    }
}

#[derive(Debug)]
struct Line {
    what: &'static str,
    quantity: u64,
    each: Cents,
}

impl Line {
    fn total(&self) -> Cents {
        Cents(self.quantity.saturating_mul(self.each.0))
    }
}

struct Receipt(Vec<Line>);

impl fmt::Display for Receipt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const WIDTH: usize = 30;
        writeln!(f, "{:^WIDTH$}", "CORNER PRINT")?;
        writeln!(f, "{}", "-".repeat(WIDTH))?;
        for line in &self.0 {
            writeln!(
                f,
                "{:<12}{:>4} @{:>5}{:>7}",
                line.what,
                line.quantity,
                line.each,
                line.total()
            )?;
        }
        let sum: u64 = self.0.iter().map(|l| l.total().0).sum();
        writeln!(f, "{}", "-".repeat(WIDTH))?;
        write!(f, "{:<20}{:>10}", "total", Cents(sum))
    }
}

fn main() {
    let receipt = Receipt(vec![
        Line { what: "poster", quantity: 2, each: Cents(250) },
        Line { what: "flyer", quantity: 100, each: Cents(12) },
    ]);
    println!("{receipt}");
    println!();
    println!("{:?}", receipt.0[0]);
}
