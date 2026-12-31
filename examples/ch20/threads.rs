use std::thread;

fn main() {
    let handles: Vec<_> = (1..=3).map(|n| thread::spawn(move || n * n)).collect();
    let squares: Vec<u32> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    println!("{squares:?}");
}
