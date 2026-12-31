fn main() {
    let queue = [("ada", 3), ("bo", 12), ("cy", 1)];

    let large = queue.iter().find(|(_, pages)| *pages > 10);
    println!("{large:?}");
    println!("{:?}", queue.iter().position(|&(name, _)| name == "cy"));
    println!("{:?}", queue.iter().max_by_key(|(_, pages)| *pages));
    println!("{:?}", queue.iter().min_by_key(|(_, pages)| *pages));
    println!("{}", queue.iter().any(|&(_, pages)| pages == 0));
    println!("{}", queue.iter().all(|&(_, pages)| pages > 0));
    let first_even = queue.iter().find_map(|&(name, p)| (p % 2 == 0).then_some(name));
    println!("{first_even:?}");
}
