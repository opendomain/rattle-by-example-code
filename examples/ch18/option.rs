fn owner(id: u8) -> Option<&'static str> {
    match id {
        1 => Some("ada"),
        _ => None,
    }
}

fn main() {
    for id in [1, 2] {
        match owner(id) {
            Some(name) => println!("{name}"),
            None => println!("unknown"),
        }
    }
    println!("{}", owner(1).unwrap()); // panics on `None`
}
