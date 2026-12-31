fn divide(a: u32, b: u32) -> u32 {
    if b == 0 {
        panic!("division by zero");
    }
    a / b
}

fn main() {
    println!("{}", divide(10, 2));
}
