fn main() {
    let boxed: Box<[u8; 64]> = Box::new([0; 64]);
    println!("{} {}", size_of_val(&boxed), size_of_val(&*boxed));
}
