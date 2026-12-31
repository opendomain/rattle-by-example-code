use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

/// A tiny generator for examples and tests. Not for anything secret.
struct Sequence(u64);

impl Sequence {
    fn next(&mut self, below: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % below
    }
}

fn main() {
    let start = Instant::now();
    thread::sleep(Duration::from_millis(20));
    println!("{}", start.elapsed() >= Duration::from_millis(20));

    let long = Duration::from_secs(3_725);
    println!("{}h {}m {}s", long.as_secs() / 3600, long.as_secs() / 60 % 60, long.as_secs() % 60);
    println!("{:?}", long.checked_sub(Duration::from_secs(4_000)));

    let (send, receive) = mpsc::channel::<u32>();
    match receive.recv_timeout(Duration::from_millis(10)) {
        Ok(n) => println!("got {n}"),
        Err(e) => println!("nothing yet: {e}"),
    }
    drop(send);
    println!("{}", receive.recv_timeout(Duration::from_millis(10)).is_err());

    let mut dice = Sequence(2024);
    let rolls: Vec<u64> = (0..6).map(|_| dice.next(6) + 1).collect();
    println!("{}", rolls.iter().all(|r| (1..=6).contains(r)));
}
