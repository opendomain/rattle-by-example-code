#![allow(clippy::all)]

fn checked_total(items: &[u32]) -> Option<u32> {
    items.iter().try_fold(0u32, |sum, &n| sum.checked_add(n))
}

fn main() {
    println!("{:?} {:?}", checked_total(&[1, 2]), checked_total(&[u32::MAX, 1]));
}
