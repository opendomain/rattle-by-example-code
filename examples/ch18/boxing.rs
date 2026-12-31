use std::error::Error;

fn pages(line: &str) -> Result<u32, Box<dyn Error>> {
    let first = line.split(' ').next().ok_or("empty order")?;
    Ok(first.parse()?)
}

fn main() {
    for line in ["7", "seven"] {
        match pages(line) {
            Ok(n) => println!("{n}"),
            Err(e) => println!("{e}"),
        }
    }
}
