#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Default)]
struct Job {
    priority: u8, // compared first
    owner: String,
}

fn main() {
    let mut jobs = vec![
        Job { priority: 2, owner: "bo".into() },
        Job { priority: 1, owner: "cy".into() },
        Job { priority: 2, owner: "ada".into() },
    ];
    jobs.sort();
    for job in &jobs {
        println!("{} {}", job.priority, job.owner);
    }
    println!("{:?}", Job::default());
    println!("{:?}", jobs.iter().max().map(|j| &j.owner));
}
