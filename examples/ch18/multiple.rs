use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum OrderError {
    Empty,
    Number(ParseIntError),
}

impl fmt::Display for OrderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrderError::Empty => write!(f, "empty order"),
            OrderError::Number(_) => write!(f, "not a number"),
        }
    }
}

impl std::error::Error for OrderError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            OrderError::Empty => None,
            OrderError::Number(e) => Some(e),
        }
    }
}

impl From<ParseIntError> for OrderError {
    fn from(e: ParseIntError) -> Self {
        OrderError::Number(e) // lets `?` convert
    }
}

fn pages(line: &str) -> Result<u32, OrderError> {
    let first = line.split_whitespace().next().ok_or(OrderError::Empty)?;
    Ok(first.parse()?)
}

fn main() {
    for line in ["12 pages", "", "many pages"] {
        match pages(line) {
            Ok(n) => println!("{n}"),
            Err(e) => println!("{e}"),
        }
    }
}
