fn fizz(n: u32) {
    if n == 0 {
        return;
    }
    let word = match (n % 3, n % 5) {
        (0, 0) => "fizzbuzz".to_string(),
        (0, _) => "fizz".to_string(),
        (_, 0) => "buzz".to_string(),
        _ => n.to_string(),
    };
    print!("{word} ");
}

fn main() {
    for n in 0..=15 {
        fizz(n);
    }
    println!();
}
