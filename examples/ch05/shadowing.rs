fn main() {
    let size = "  42 ";
    let size = size.trim(); // a new binding with the same name
    let size: u32 = size.parse().expect("a number");
    {
        let size = size * 2; // gone at the closing brace
        println!("inner {size}");
    }
    println!("outer {size}");
}
