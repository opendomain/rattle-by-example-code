use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    let producer = thread::spawn(move || {
        for job in ["poster", "flyer"] {
            tx.send(job).expect("receiver alive");
        }
    });
    for job in rx {
        println!("got {job}");
    }
    producer.join().unwrap();
}
