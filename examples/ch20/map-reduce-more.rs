use std::thread;

fn words(text: &str) -> usize {
    text.split_whitespace().count()
}

fn main() {
    let chapters = ["one two three", "four", "", "five six"];
    let handles: Vec<_> = chapters
        .into_iter()
        .map(|c| thread::spawn(move || words(c))) // map
        .collect();
    let total: usize = handles.into_iter().map(|h| h.join().unwrap()).sum(); // reduce
    println!("{total} words");
    let workers = thread::available_parallelism().map_or(1, |n| n.get());
    println!("{}", workers >= 1);
}
