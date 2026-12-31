fn main() {
    for n in [0, 4, 7, 99] {
        match n {
            0 => println!("none"),
            even if even % 2 == 0 => println!("{even} is even"),
            small @ 1..=9 => println!("{small} is small and odd"),
            other => println!("{other}"),
        }
    }
}
