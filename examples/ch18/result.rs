use std::num::ParseIntError;

type Parsed<T> = Result<T, ParseIntError>; // an alias, as `std::io` does

fn total(a: &str, b: &str) -> Parsed<u32> {
    let a: u32 = a.parse()?;
    let b: u32 = b.parse()?;
    Ok(a.saturating_add(b))
}

fn main() {
    println!("{:?}", total("2", "3"));
    match total("2", "three") {
        Ok(n) => println!("{n}"),
        Err(e) => println!("bad input: {e}"),
    }
}
