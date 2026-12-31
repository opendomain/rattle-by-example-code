fn count_above(readings: &[u32], limit: u32) -> usize {
    let mut count = 0;
    for &x in readings {
        if x > limit {
            count += 1;
        }
    }
    count
}

fn main() {
    println!("{}", count_above(&[3, 9, 12, 1], 5));
}
