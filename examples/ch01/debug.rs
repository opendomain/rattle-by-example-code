#[derive(Debug)]
struct Job {
    owner: &'static str,
    pages: u8,
}

fn main() {
    let job = Job { owner: "ada", pages: 3 };
    println!("{job:?}");
    println!("{job:#?}");
}
