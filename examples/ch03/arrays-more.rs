fn describe(items: &[u32]) {
    println!(
        "len {} first {:?} last {:?}",
        items.len(),
        items.first(),
        items.last()
    );
}

fn main() {
    let mut week = [3, 1, 4, 1, 5, 9, 2];
    describe(&week);
    describe(&week[5..]);
    describe(&[]);

    week.sort();
    println!("{week:?}");
    println!("{} {}", week.contains(&9), week.iter().sum::<u32>());
    for window in week[..4].windows(2) {
        print!("{window:?} ");
    }
    println!();
    for chunk in week.chunks(3) {
        print!("{chunk:?} ");
    }
    println!();
    let squares: [usize; 6] = std::array::from_fn(|i| i * i);
    println!("{squares:?}");
}
