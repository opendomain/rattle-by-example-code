trait Shape {
    fn area(&self) -> u32;
}
struct Square(u32);
struct Strip(u32);
impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}
impl Shape for Strip {
    fn area(&self) -> u32 {
        self.0
    }
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(3)), Box::new(Strip(4))];
    for s in &shapes {
        println!("{}", s.area());
    }
}
