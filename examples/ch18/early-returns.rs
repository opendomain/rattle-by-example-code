use std::num::ParseIntError;

fn product(a: &str, b: &str) -> Result<u32, ParseIntError> {
    let a = match a.parse::<u32>() {
        Ok(n) => n,
        Err(e) => return Err(e),
    };
    let b = match b.parse::<u32>() {
        Ok(n) => n,
        Err(e) => return Err(e),
    };
    Ok(a.saturating_mul(b))
}

fn product_short(a: &str, b: &str) -> Result<u32, ParseIntError> {
    Ok(a.parse::<u32>()?.saturating_mul(b.parse()?))
}

fn main() {
    println!("{:?}", product("6", "7"));
    println!("{}", product("6", "7") == product_short("6", "7"));
    println!("{}", product_short("6", "seven").is_err());
}
