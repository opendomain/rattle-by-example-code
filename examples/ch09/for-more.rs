fn main() {
    let jobs = vec![String::from("flyer"), String::from("poster")];

    for job in &jobs {
        println!("{} ({})", job, job.len());
    }
    for (number, job) in jobs.iter().enumerate().rev() {
        println!("#{number} {job}");
    }
    for letter in ('a'..='e').step_by(2) {
        print!("{letter}");
    }
    println!();
    for (name, pages) in jobs.into_iter().zip([2, 8]) {
        println!("{name}: {pages}"); // `name` is now an owned `String`
    }
}
