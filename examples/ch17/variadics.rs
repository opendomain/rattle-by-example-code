fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}

macro_rules! longest {
    ($only:expr) => {
        $only
    };
    ($first:expr, $($rest:expr),+) => {
        longer($first, longest!($($rest),+))
    };
}

fn main() {
    println!("{}", longest!("a"));
    println!("{}", longest!("ab", "abcd", "abc"));
}
