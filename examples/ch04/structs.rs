#[derive(Debug, Clone, Copy)]
struct Job {
    owner: u32,
    pages: u8,
}

struct Cents(u32); // a tuple struct
struct Ready; // a unit struct

fn main() {
    let owner = 7;
    let job = Job { owner, pages: 3 };
    let longer = Job { pages: 9, ..job };
    println!("{job:?} {}", longer.owner);
    let Job { pages, .. } = longer;
    let Cents(amount) = Cents(u32::from(pages) * 10);
    let _state = Ready;
    println!("{amount}");
}
