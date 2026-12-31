trait Screen {
    fn show(&self) -> &str;
}
trait Paper {
    fn show(&self) -> &str;
}
struct Receipt;
impl Screen for Receipt {
    fn show(&self) -> &str {
        "on screen"
    }
}
impl Paper for Receipt {
    fn show(&self) -> &str {
        "on paper"
    }
}

fn main() {
    println!("{}", Screen::show(&Receipt));
    println!("{}", <Receipt as Paper>::show(&Receipt));
}
