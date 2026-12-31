#[derive(Debug)]
struct Owner(&'static str);

#[derive(Debug)]
enum State {
    Waiting,
    Printing { done: u8, of: u8 },
}

#[derive(Debug)]
struct Job {
    owner: Owner,
    state: State,
    tags: Vec<&'static str>,
}

fn main() {
    let jobs = [
        Job { owner: Owner("ada"), state: State::Waiting, tags: vec![] },
        Job { owner: Owner("bo"), state: State::Printing { done: 2, of: 9 }, tags: vec!["rush"] },
    ];
    println!("{jobs:?}");
    println!("{:#?}", jobs[1]);

    // `dbg!` prints the file, line, expression and value to standard error,
    // then hands the value back, so it can sit inside an expression.
    let pages = dbg!(3 * 4) + 1;
    println!("{pages}");
}
