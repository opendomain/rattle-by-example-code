use std::cmp::Ordering;
use std::collections::{BTreeSet, HashSet};
use std::hash::{Hash, Hasher};

/// Two tickets are the same ticket if they have the same number.
#[derive(Debug, Clone)]
struct Ticket {
    number: u32,
    urgent: bool,
    note: String,
}

impl PartialEq for Ticket {
    fn eq(&self, other: &Self) -> bool {
        self.number == other.number
    }
}
impl Eq for Ticket {}

impl Hash for Ticket {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.number.hash(state); // must agree with `eq`
    }
}

impl Ord for Ticket {
    fn cmp(&self, other: &Self) -> Ordering {
        // urgent first, then by number
        other.urgent.cmp(&self.urgent).then(self.number.cmp(&other.number))
    }
}
impl PartialOrd for Ticket {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn ticket(number: u32, urgent: bool, note: &str) -> Ticket {
    Ticket { number, urgent, note: note.into() }
}

fn main() {
    let all = [ticket(3, false, "menus"), ticket(1, false, "badges"), ticket(2, true, "banner")];
    let ordered: BTreeSet<Ticket> = all.iter().cloned().collect();
    for t in &ordered {
        println!("{} {} {}", t.number, t.urgent, t.note);
    }
    let mut seen: HashSet<Ticket> = all.iter().cloned().collect();
    println!("{}", seen.insert(ticket(3, false, "changed note")));
    println!("{}", ticket(3, false, "x") == ticket(3, false, "y"));
}
