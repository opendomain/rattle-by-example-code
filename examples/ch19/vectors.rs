fn main() {
    let mut queue: Vec<u32> = (1..=4).collect();
    queue.push(5);
    println!("{:?} {}", queue.pop(), queue.len());
    queue.retain(|n| n % 2 == 0);
    println!("{queue:?} {:?}", queue.get(10));
}
