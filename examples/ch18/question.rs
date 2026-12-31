fn initial_of_second(text: &str) -> Option<char> {
    text.split(' ').nth(1)?.chars().next()
}

fn main() {
    println!("{:?}", initial_of_second("corner print"));
    println!("{:?}", initial_of_second("corner"));
}
