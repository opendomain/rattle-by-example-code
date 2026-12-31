use std::collections::VecDeque;
use std::fmt::Debug;

#[derive(Debug)]
struct Bounded<T, const N: usize> {
    items: VecDeque<T>,
}

#[derive(Debug, PartialEq)]
struct Full<T>(T); // hands the refused item back

impl<T, const N: usize> Bounded<T, N> {
    fn new() -> Self {
        Bounded { items: VecDeque::new() }
    }

    fn push(&mut self, item: T) -> Result<(), Full<T>> {
        if self.items.len() == N {
            return Err(Full(item));
        }
        self.items.push_back(item);
        Ok(())
    }

    fn pop(&mut self) -> Option<T> {
        self.items.pop_front()
    }

    fn len(&self) -> usize {
        self.items.len()
    }
}

impl<T: Debug, const N: usize> Bounded<T, N> {
    fn show(&self) -> String {
        format!("{}/{N} {:?}", self.len(), self.items)
    }
}

fn drain_into<T, const A: usize, const B: usize>(
    from: &mut Bounded<T, A>,
    to: &mut Bounded<T, B>,
) -> usize {
    let mut moved = 0;
    while to.len() < B {
        let Some(item) = from.pop() else { break };
        if to.push(item).is_err() {
            unreachable!("there was room");
        }
        moved += 1;
    }
    moved
}

fn main() {
    let mut inbox: Bounded<String, 3> = Bounded::new();
    for name in ["a", "b", "c", "d"] {
        match inbox.push(name.to_string()) {
            Ok(()) => println!("queued {name}"),
            Err(Full(back)) => println!("no room for {back}"),
        }
    }
    let mut printer: Bounded<String, 2> = Bounded::new();
    println!("moved {}", drain_into(&mut inbox, &mut printer));
    println!("{}", inbox.show());
    println!("{}", printer.show());
}
