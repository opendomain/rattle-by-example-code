use std::collections::BTreeSet;
use std::collections::HashSet;

fn main() {
    let mon: HashSet<&str> = ["ada", "bo"].into();
    let tue: HashSet<&str> = ["bo", "cy"].into();
    let both: BTreeSet<_> = mon.intersection(&tue).collect();
    let any: BTreeSet<_> = mon.union(&tue).collect();
    println!("{both:?} {any:?}");
}
