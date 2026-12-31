#![deny(unused_mut)] // make one warning an error for the whole file

#[allow(dead_code)] // kept for the next release
struct Spare {
    id: u32,
}

/// The value matters: a caller who drops it has probably made a mistake.
#[must_use = "a reservation that is ignored is never released"]
struct Reservation(u32);

fn reserve(pages: u32) -> Reservation {
    Reservation(pages)
}

#[allow(unused_variables)]
fn main() {
    let ignored = 5;
    let held = reserve(3);
    println!("{}", held.0);
}
