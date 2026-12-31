use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Age(u8);

impl Age {
    fn new(years: u8) -> Option<Age> {
        (years <= 130).then_some(Age(years))
    }
}

struct Names(Vec<&'static str>);

// `Vec` and `Display` both come from the library; `Names` is ours.
impl fmt::Display for Names {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.join(" & "))
    }
}

fn main() {
    println!("{:?} {:?}", Age::new(30), Age::new(200));
    println!("{}", Age::new(18) > Age::new(17));
    println!("{}", Names(vec!["ada", "bo"]));
}
