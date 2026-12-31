#[derive(Debug)]
enum List {
    Nil,
    Cons(u32, Box<List>),
}

use List::{Cons, Nil};

impl List {
    fn prepend(self, value: u32) -> List {
        Cons(value, Box::new(self))
    }

    fn sum(&self) -> u64 {
        let mut total = 0;
        let mut node = self;
        while let Cons(value, tail) = node {
            total += u64::from(*value);
            node = tail;
        }
        total
    }

    fn show(&self) -> String {
        match self {
            Cons(value, tail) => format!("{value}, {}", tail.show()),
            Nil => "end".to_string(),
        }
    }
}

fn main() {
    let list = Nil.prepend(1).prepend(2).prepend(3);
    println!("{}", list.show());
    println!("{}", list.sum());
}
