use std::collections::HashMap;

#[derive(PartialEq, Eq, Hash)]
struct Slot(u8, u8);

fn main() {
    let mut booked = HashMap::new();
    booked.insert(Slot(1, 2), "ada");
    println!("{:?} {:?}", booked.get(&Slot(1, 2)), booked.get(&Slot(2, 1)));
}
