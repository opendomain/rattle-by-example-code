//! Page ranges, as typed into a print dialog.

use std::ops::RangeInclusive;

/// Parses a range such as `"3"` or `"2-5"`.
///
/// Pages count from 1. Spaces around the numbers are ignored.
///
/// # Errors
/// Returns a message if the text is not a number or a pair of numbers,
/// if a page is 0, or if the range runs backwards.
///
/// # Examples
/// ```
/// assert_eq!(ranges::parse("2-5"), Ok(2..=5));
/// ```
pub fn parse(text: &str) -> Result<RangeInclusive<u32>, String> {
    let (first, last) = text.split_once('-').unwrap_or((text, text));
    let number = |part: &str| match part.trim().parse::<u32>() {
        Ok(0) => Err("pages start at 1".to_string()),
        Ok(n) => Ok(n),
        Err(_) => Err(format!("'{}' is not a page number", part.trim())),
    };
    let (first, last) = (number(first)?, number(last)?);
    if first > last {
        return Err(format!("{first}-{last} runs backwards"));
    }
    Ok(first..=last)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_documented_example_holds() {
        assert_eq!(super::parse("2-5"), Ok(2..=5));
    }
}

fn main() {
    for text in ["3", " 2 - 5 ", "0", "5-2", "a-b"] {
        println!("{text:?}: {:?}", parse(text));
    }
}
