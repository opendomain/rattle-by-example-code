#[derive(Debug)]
struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Self {
        Stack { items: Vec::new() }
    }
    fn push(&mut self, item: T) {
        self.items.push(item);
    }
    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }
    fn peek(&self) -> Option<&T> {
        self.items.last()
    }
}

// Only stacks of numbers can be totalled.
impl Stack<u32> {
    fn total(&self) -> u32 {
        self.items.iter().sum()
    }
}

fn swap<A, B>((a, b): (A, B)) -> (B, A) {
    (b, a)
}

fn main() {
    let mut pages = Stack::new();
    pages.push(3u32);
    pages.push(9);
    println!("{} {:?} {:?}", pages.total(), pages.peek(), pages);

    let mut words: Stack<&str> = Stack::new();
    words.push("a");
    println!("{:?} {:?}", words.pop(), words.pop());
    println!("{:?}", swap((1, "one")));
}
