use std::thread;

fn main() {
    let pages = [3u32, 1, 4, 1, 5, 9, 2, 6];
    let total: u32 = thread::scope(|s| {
        let parts: Vec<_> = pages
            .chunks(3)
            .map(|chunk| s.spawn(move || chunk.iter().sum::<u32>()))
            .collect();
        parts.into_iter().map(|p| p.join().unwrap()).sum()
    });
    println!("{total}");
}
