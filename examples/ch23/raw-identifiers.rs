fn r#try(n: u8) -> u8 {
    n
}

fn main() {
    let r#gen = r#try(1); // `gen` is reserved since edition 2024
    println!("{gen2}", gen2 = r#gen);
}
