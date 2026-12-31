#[derive(Debug)]
struct Fault(String);

impl From<std::num::ParseIntError> for Fault {
    fn from(e: std::num::ParseIntError) -> Self {
        Fault(e.to_string())
    }
}

fn read(text: &str) -> Result<u8, Fault> {
    Ok(text.parse()?) // ParseIntError becomes Fault here
}

fn main() -> Result<(), Fault> {
    println!("{}", read("8")?);
    println!("{:?}", read("800"));
    Ok(())
}
