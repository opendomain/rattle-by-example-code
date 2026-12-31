use std::error::Error;
use std::fmt;

#[derive(Debug)]
struct LineError {
    line: usize,
    cause: std::num::ParseIntError,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}", self.line)
    }
}

impl Error for LineError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.cause)
    }
}

fn total(lines: &[&str]) -> Result<u32, LineError> {
    let mut sum = 0u32;
    for (index, text) in lines.iter().enumerate() {
        let n: u32 = text.parse().map_err(|cause| LineError { line: index + 1, cause })?;
        sum = sum.saturating_add(n);
    }
    Ok(sum)
}

fn main() {
    if let Err(e) = total(&["4", "5", "six"]) {
        println!("{e}");
        if let Some(cause) = e.source() {
            println!("caused by: {cause}");
        }
    }
}
