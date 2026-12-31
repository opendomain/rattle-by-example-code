fn first_digit(text: &str) -> Option<u32> {
    let Some(c) = text.chars().next() else {
        return None; // `let else` must leave
    };
    c.to_digit(10)
}

fn main() {
    if let Some(d) = first_digit("7 pages") {
        println!("starts with {d}");
    }
    let mut queue = vec![1, 2, 3];
    while let Some(job) = queue.pop() {
        print!("{job} ");
    }
    println!("{:?}", first_digit(""));
}
