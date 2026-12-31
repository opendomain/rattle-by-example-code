use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Day {
    Mon,
    Tue,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Slot {
    day: Day,
    hour: u8,
}

fn main() {
    let mut diary = BTreeMap::new();
    diary.insert(Slot { day: Day::Tue, hour: 9 }, "banner");
    diary.insert(Slot { day: Day::Mon, hour: 14 }, "menus");
    let previous = diary.insert(Slot { day: Day::Mon, hour: 14 }, "tickets");
    println!("{previous:?}");
    for (slot, job) in &diary {
        println!("{:?} {:>2}:00 {job}", slot.day, slot.hour);
    }
}
