/// A tiny property test with no library: many pseudo-random inputs, one statement.
fn split(cents: u32) -> (u32, u32) {
    (cents / 100, cents % 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitting_loses_nothing() {
        let mut seed = 1u32;
        for _ in 0..10_000 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let (whole, rest) = split(seed);
            assert!(rest < 100);
            assert_eq!(whole * 100 + rest, seed);
        }
    }
}

fn main() {
    println!("{:?}", split(1234));
}
