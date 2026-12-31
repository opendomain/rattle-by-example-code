use std::panic::Location;

#[track_caller]
fn must_be_positive(n: i64) -> i64 {
    if n <= 0 {
        let at = Location::caller();
        println!("rejected {n}, asked for on line {}", at.line());
        return 1;
    }
    n
}

fn describe(e: &dyn std::error::Error) -> String {
    let mut text = e.to_string();
    let mut cause = e.source();
    while let Some(c) = cause {
        text.push_str(&format!(" <- {c}"));
        cause = c.source();
    }
    text
}

#[derive(Debug)]
struct Loading(std::num::ParseIntError);

impl std::fmt::Display for Loading {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "could not load the settings")
    }
}

impl std::error::Error for Loading {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

fn main() {
    let a = must_be_positive(-4);
    let b = must_be_positive(a);
    println!("{a} {b}");

    let failure = "ten".parse::<u32>().map_err(Loading).unwrap_err();
    println!("{}", describe(&failure));
}
