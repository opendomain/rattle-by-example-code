#[derive(Clone, Copy)]
enum Priority {
    Low,
    Normal = 5,
    High,
}

fn main() {
    println!("{} {} {}", Priority::Low as u8, Priority::Normal as u8, Priority::High as u8);
}
