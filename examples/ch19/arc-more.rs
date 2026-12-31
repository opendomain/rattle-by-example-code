use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let total = Arc::new(Mutex::new(0u32));
    let workers: Vec<_> = (1..=4)
        .map(|n| {
            let total = Arc::clone(&total);
            thread::spawn(move || {
                *total.lock().unwrap() += n;
            })
        })
        .collect();
    for worker in workers {
        worker.join().unwrap();
    }
    println!("{}", total.lock().unwrap());
    println!("{}", Arc::strong_count(&total));
}
