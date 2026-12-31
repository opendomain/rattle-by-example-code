fn debit(available: u8, pages: u8) -> Option<u8> {
    available.checked_sub(pages) // `None` in place of a wrong answer
}

fn main() {
    println!("{:?}", debit(10, 3));
    println!("{:?}", debit(3, 10));
}
