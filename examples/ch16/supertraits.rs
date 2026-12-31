trait Named {
    fn name(&self) -> String;
}

trait Greets: Named {
    fn greet(&self) -> String {
        format!("hello from {}", self.name())
    }
}

struct Kiosk;
impl Named for Kiosk {
    fn name(&self) -> String {
        "kiosk".into()
    }
}
impl Greets for Kiosk {}

fn main() {
    println!("{}", Kiosk.greet());
}
