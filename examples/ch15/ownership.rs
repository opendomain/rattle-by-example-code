fn print(job: String) {
    println!("printing {job}");
}

fn main() {
    let job = String::from("poster");
    let copy = job.clone();
    print(job);
    // println!("{job}"); // error[E0382]: borrow of moved value
    println!("still have {copy}");
}
