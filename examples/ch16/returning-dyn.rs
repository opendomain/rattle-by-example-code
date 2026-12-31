trait Speak {
    fn say(&self) -> &'static str;
}
struct Kiosk;
struct Clerk;
impl Speak for Kiosk {
    fn say(&self) -> &'static str {
        "insert card"
    }
}
impl Speak for Clerk {
    fn say(&self) -> &'static str {
        "good morning"
    }
}

fn greeter(hour: u8) -> Box<dyn Speak> {
    if (9..17).contains(&hour) { Box::new(Clerk) } else { Box::new(Kiosk) }
}

fn main() {
    for hour in [8, 12, 22] {
        println!("{hour}: {}", greeter(hour).say());
    }
}
