use std::fmt;

struct Colour {
    red: u8,
    green: u8,
    blue: u8,
}

impl fmt::Display for Colour {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {}, {})", self.red, self.green, self.blue)
    }
}

impl fmt::UpperHex for Colour {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            write!(f, "#")?;
        }
        write!(f, "{:02X}{:02X}{:02X}", self.red, self.green, self.blue)
    }
}

fn main() {
    for c in [
        Colour { red: 0, green: 0, blue: 0 },
        Colour { red: 255, green: 128, blue: 7 },
    ] {
        println!("{c} is {c:X} or {c:#X}");
    }
}
