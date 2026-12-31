fn main() {
    println!("{}", is_leap(2024)); // defined below, which is fine
    println!("{}", is_leap(1900));
    println!("{}", days_in(2026, 2));
    report(&[3, 1, 4]);
}

fn is_leap(year: u32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn days_in(year: u32, month: u8) -> u8 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn report(pages: &[u32]) {
    let (count, total) = (pages.len(), pages.iter().sum::<u32>());
    println!("{count} jobs, {total} pages");
}
