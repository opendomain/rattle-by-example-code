#[derive(Debug)]
enum Refused {
    NoCredit { short: u32 },
    Closed,
}

fn charge(balance: &mut u32, cents: u32, open: bool) -> Result<u32, Refused> {
    if !open {
        return Err(Refused::Closed);
    }
    *balance = balance
        .checked_sub(cents)
        .ok_or_else(|| Refused::NoCredit { short: cents - *balance })?;
    Ok(*balance)
}

fn main() {
    let mut balance = 100;
    println!("{:?}", charge(&mut balance, 30, true));
    println!("{:?}", charge(&mut balance, 90, true));
    println!("{:?}", charge(&mut balance, 1, false));
    println!("{balance}"); // unchanged by the two refusals
}
