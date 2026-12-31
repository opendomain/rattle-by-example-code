use std::num::ParseIntError;

fn double(text: &str) -> Result<u32, ParseIntError> {
    text.parse::<u32>().map(|n| n.saturating_mul(2))
}

fn main() {
    println!("{:?}", double("21"));
    println!("{}", double("x").is_err());
    println!("{:?}", double("5").and_then(|n| double(&n.to_string())));
    println!("{:?}", double("?").map_err(|e| format!("bad number: {e}")));
    println!("{}", double("").unwrap_or(0));
}
