use std::collections::BTreeMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug, Clone, Copy)]
struct Job {
    id: u32,
    pages: u32,
}

#[derive(Debug)]
struct Done {
    id: u32,
    cents: u32,
}

fn printer(jobs: Arc<Mutex<Receiver<Job>>>, done: Sender<Done>) -> u32 {
    let mut handled = 0;
    loop {
        // Hold the lock only while taking a job, not while printing it.
        let next = jobs.lock().unwrap().recv();
        let Ok(job) = next else {
            return handled; // every sender has gone
        };
        let cents = job.pages.saturating_mul(10);
        done.send(Done { id: job.id, cents }).expect("collector alive");
        handled += 1;
    }
}

fn main() {
    let (send_job, receive_job) = mpsc::channel();
    let (send_done, receive_done) = mpsc::channel();
    let shared = Arc::new(Mutex::new(receive_job));

    let printers: Vec<_> = (0..2)
        .map(|_| {
            let jobs = Arc::clone(&shared);
            let done = send_done.clone();
            thread::spawn(move || printer(jobs, done))
        })
        .collect();
    drop(send_done); // so that the collector's loop can end

    for id in 1..=6 {
        send_job.send(Job { id, pages: id * 3 }).expect("printers alive");
    }
    drop(send_job); // tells the printers that no more is coming

    // Results arrive in any order; a sorted map puts them back.
    let results: BTreeMap<u32, u32> = receive_done.iter().map(|d| (d.id, d.cents)).collect();
    let handled: u32 = printers.into_iter().map(|p| p.join().unwrap()).sum();
    for (id, cents) in &results {
        println!("job {id}: {cents}");
    }
    println!("{handled} jobs, {} cents", results.values().sum::<u32>());
}
