use std::fmt;

struct Money(i64);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let cents = self.0.unsigned_abs();
        let text = format!("{sign}{}.{:02}", cents / 100, cents % 100);
        f.pad(&text) // applies the caller's width and alignment
    }
}

struct Hex(u32);

impl fmt::Display for Hex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            write!(f, "0x{:04X}", self.0)
        } else {
            write!(f, "{:04X}", self.0)
        }
    }
}

fn main() {
    println!("[{}]", Money(-5));
    println!("[{:>8}]", Money(1999));
    println!("[{:<8}]", Money(7));
    println!("{} {:#}", Hex(255), Hex(255));
    let text = Money(100).to_string(); // `Display` gives `to_string`
    println!("{}", text.len());
}
