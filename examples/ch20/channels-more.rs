use std::sync::mpsc;
use std::thread;

enum Message {
    Job(u32),
    Stop,
}

fn main() {
    let (jobs, inbox) = mpsc::channel();
    let (results, done) = mpsc::channel();

    let worker = thread::spawn(move || {
        for message in inbox {
            match message {
                Message::Job(pages) => results.send(pages * 10).expect("main is listening"),
                Message::Stop => break,
            }
        }
    });

    for pages in [2, 5] {
        jobs.send(Message::Job(pages)).expect("worker is running");
    }
    jobs.send(Message::Stop).expect("worker is running");
    for cents in done {
        println!("{cents}");
    }
    worker.join().unwrap();
}
