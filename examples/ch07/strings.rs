use std::str::FromStr;

#[derive(Debug)]
struct Job(String, u8);

impl FromStr for Job {
    type Err = String;
    fn from_str(line: &str) -> Result<Self, String> {
        let (owner, pages) = line.split_once(':').ok_or("no colon")?;
        let pages = pages.trim().parse().map_err(|e| format!("{e}"))?;
        Ok(Job(owner.to_string(), pages))
    }
}

fn main() {
    println!("{:?}", "ada: 3".parse::<Job>());
    println!("{:?}", "ada 3".parse::<Job>());
    println!("{:?}", "ada: 999".parse::<Job>());
    println!("{}", 42.to_string() + "!");
}
