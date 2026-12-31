#[derive(Debug, PartialEq)]
pub enum Refused {
    Empty,
    TooLong,
}

pub fn admit(pages: u32) -> Result<u8, Refused> {
    match u8::try_from(pages) {
        Ok(0) => Err(Refused::Empty),
        Ok(n) => Ok(n),
        Err(_) => Err(Refused::TooLong),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edges() {
        assert_eq!(admit(0), Err(Refused::Empty));
        assert_eq!(admit(1), Ok(1));
        assert_eq!(admit(255), Ok(255));
        assert_eq!(admit(256), Err(Refused::TooLong));
    }

    #[test]
    fn a_table_of_cases() {
        for (input, accepted) in [(3, true), (0, false), (u32::MAX, false)] {
            assert_eq!(admit(input).is_ok(), accepted, "input {input}");
        }
    }

    #[test]
    fn every_byte_value_is_kept() {
        assert!((1..=255).all(|n| admit(n) == Ok(n as u8)));
    }

    #[test]
    #[should_panic(expected = "Empty")]
    fn unwrap_reports_the_reason() {
        admit(0).unwrap();
    }
}

fn main() {
    println!("{:?}", admit(7));
}
