enum Status {
    Queued,
    Done,
}

fn main() {
    use Status::{Done, Queued};
    for status in [Queued, Done] {
        println!(
            "{}",
            match status {
                Queued => "waiting",
                Done => "finished",
            }
        );
    }
}
