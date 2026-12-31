fn debit(available: u8, pages: u8) -> u8 {
    assert!(pages <= available, "requires: enough pages");
    let left = available - pages;
    debug_assert_eq!(u32::from(left) + u32::from(pages), u32::from(available));
    left
}

fn main() {
    println!("{}", debit(10, 3));
}
