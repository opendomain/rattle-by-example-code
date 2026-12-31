use std::collections::HashMap;

type Cents = u64;
type Ledger = HashMap<&'static str, Cents>;
type Table<T> = Vec<(&'static str, T)>;

fn total(ledger: &Ledger) -> Cents {
    ledger.values().sum()
}

fn main() {
    let ledger: Ledger = [("ada", 120), ("bo", 80)].into();
    println!("{}", total(&ledger));
    let flags: Table<bool> = vec![("paid", true)];
    println!("{flags:?}");
    let pages: u64 = 3;
    let cost: Cents = pages; // same type, so this is allowed, meaningful or not
    println!("{cost}");
}
