struct Job {
    owner: u32,
    pages: u8,
}

fn main() {
    let (a, .., c) = (1, 2, 3, 4);
    println!("{a} {c}");

    match [5, 6, 7, 8] {
        [first, .., last] => println!("{first} {last}"),
    }
    let list: &[u8] = &[1, 2, 3];
    match list {
        [] => println!("empty"),
        [head, tail @ ..] => println!("{head} then {tail:?}"),
    }

    let Job { owner: who, pages } = Job { owner: 9, pages: 2 };
    println!("{who} {pages}");

    match &Some((1, 'x')) {
        &Some((n, ref letter)) => println!("{n} {letter}"),
        &None => println!("nothing"),
    }
}
