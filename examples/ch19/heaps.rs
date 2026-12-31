use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

fn main() {
    let mut urgent = BinaryHeap::new();
    for job in [(2, "flyers"), (9, "menus"), (5, "badges")] {
        urgent.push(job); // ordered by the first field, then the second
    }
    println!("{:?}", urgent.peek());
    while let Some((priority, name)) = urgent.pop() {
        print!("{name}({priority}) ");
    }
    println!();

    let mut soonest: BinaryHeap<_> = [30, 5, 12].into_iter().map(Reverse).collect();
    if let Some(Reverse(minutes)) = soonest.pop() {
        println!("next in {minutes} minutes");
    }

    let mut line: VecDeque<&str> = VecDeque::from(["ada", "bo"]);
    line.push_back("cy");
    line.push_front("boss");
    println!("{:?} {:?}", line.pop_front(), line);
}
