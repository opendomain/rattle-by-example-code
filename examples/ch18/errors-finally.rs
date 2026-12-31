struct Guard(&'static str);

impl Drop for Guard {
    fn drop(&mut self) {
        println!("  closing {}", self.0);
    }
}

fn work(input: &str) -> Result<u32, std::num::ParseIntError> {
    let _file = Guard("the file");
    let _lock = Guard("the lock");
    let n: u32 = input.parse()?;
    println!("  parsed {n}");
    Ok(n)
}

fn main() {
    for input in ["12", "x"] {
        println!("{input:?}");
        let result = work(input);
        println!("  {result:?}");
    }
}
