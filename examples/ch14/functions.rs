struct Pair<T> {
    a: T,
    b: T,
}

impl<T: std::fmt::Display + PartialOrd> Pair<T> {
    fn largest(&self) -> &T {
        if self.a >= self.b { &self.a } else { &self.b }
    }
}

fn first<T>(items: &[T]) -> Option<&T> {
    items.first()
}

fn main() {
    println!("{}", Pair { a: 3, b: 9 }.largest());
    println!("{}", Pair { a: "bo", b: "ada" }.largest());
    println!("{:?}", first::<u8>(&[]));
}
