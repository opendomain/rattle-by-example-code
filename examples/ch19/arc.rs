use std::sync::Arc;
use std::thread;

fn main() {
    let price_list = Arc::new(vec![10, 25]);
    let copy = Arc::clone(&price_list);
    let worker = thread::spawn(move || copy.iter().sum::<u32>());
    println!("{} {}", worker.join().unwrap(), price_list.len());
}
