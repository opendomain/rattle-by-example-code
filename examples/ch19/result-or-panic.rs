const PRICES: &str = "10,25,80";

fn main() {
    // The text is part of the program, so a failure here is a bug: `expect`.
    let prices: Vec<u32> = PRICES
        .split(',')
        .map(|p| p.parse().expect("PRICES holds numbers"))
        .collect();
    println!("{prices:?}");

    // What a user typed can be wrong: handle it.
    match "eight".parse::<u32>() {
        Ok(n) => println!("{n}"),
        Err(e) => println!("please type a number ({e})"),
    }
}
