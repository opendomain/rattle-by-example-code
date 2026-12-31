trait Area {
    fn area(&self) -> u64;
    fn name(&self) -> &'static str;
}

struct Square(u64);
struct Sheet(u64, u64);

impl Area for Square {
    fn area(&self) -> u64 {
        self.0 * self.0
    }
    fn name(&self) -> &'static str {
        "square"
    }
}

impl Area for Sheet {
    fn area(&self) -> u64 {
        self.0 * self.1
    }
    fn name(&self) -> &'static str {
        "sheet"
    }
}

fn largest_static<T: Area>(items: &[T]) -> Option<&T> {
    items.iter().max_by_key(|i| i.area())
}

fn largest_dynamic<'a>(items: &[&'a dyn Area]) -> Option<&'a dyn Area> {
    items.iter().copied().max_by_key(|i| i.area())
}

fn main() {
    let squares = [Square(2), Square(5), Square(3)];
    if let Some(s) = largest_static(&squares) {
        println!("{} {}", s.name(), s.area());
    }

    let a = Square(10);
    let b = Sheet(21, 30);
    let mixed: [&dyn Area; 2] = [&a, &b];
    if let Some(s) = largest_dynamic(&mixed) {
        println!("{} {}", s.name(), s.area());
    }
    println!("{} {}", size_of::<&Square>(), size_of::<&dyn Area>());
}
