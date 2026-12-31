struct Job {
    owner: String,
    pages: u8,
}

fn main() {
    let job = Job { owner: "ada".to_string(), pages: 3 };
    let Job { owner, ref pages } = job;
    println!("{owner} {pages}");
    println!("{}", job.pages); // the other field is still there
}
