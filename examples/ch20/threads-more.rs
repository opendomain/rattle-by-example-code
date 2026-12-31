use std::thread;
use std::time::Duration;

fn main() {
    let slow = thread::spawn(|| {
        thread::sleep(Duration::from_millis(20));
        "slow"
    });
    let quick = thread::spawn(|| "quick");

    // Joining in this order gives this order, whichever finished first.
    println!("{}", slow.join().unwrap());
    println!("{}", quick.join().unwrap());

    let mut counts = [0u32; 3];
    thread::scope(|scope| {
        for (i, slot) in counts.iter_mut().enumerate() {
            scope.spawn(move || *slot = (i as u32 + 1) * 10);
        }
    }); // every thread has ended here
    println!("{counts:?}");
}
