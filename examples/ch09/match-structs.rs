struct Job {
    owner: &'static str,
    pages: u32,
    colour: bool,
}

fn queue_for(job: &Job) -> &'static str {
    match job {
        Job { pages: 0, .. } => "rejected",
        Job { owner: "boss", .. } => "front",
        Job { colour: true, pages: 1..=5, .. } => "quick colour",
        Job { colour: true, .. } => "colour",
        _ => "plain",
    }
}

fn main() {
    let jobs = [
        Job { owner: "ada", pages: 0, colour: false },
        Job { owner: "boss", pages: 90, colour: true },
        Job { owner: "bo", pages: 2, colour: true },
        Job { owner: "cy", pages: 9, colour: false },
    ];
    for job in &jobs {
        println!("{}: {}", job.owner, queue_for(job));
    }
}
