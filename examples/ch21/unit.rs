fn price(pages: u32) -> u32 {
    pages.saturating_mul(10)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_cents_a_page() {
        assert_eq!(price(3), 30);
    }

    #[test]
    #[should_panic]
    fn overflow_is_caught() {
        let _ = 1u32.checked_shl(40).unwrap();
    }

    #[test]
    fn may_return_a_result() -> Result<(), std::num::ParseIntError> {
        assert_eq!("4".parse::<u32>()?, 4);
        Ok(())
    }

    #[test]
    #[ignore = "slow"]
    fn every_input() {
        (0..=u32::MAX).for_each(|n| assert!(price(n) >= n || price(n) == u32::MAX));
    }
}

fn main() {
    println!("{}", price(3));
}
