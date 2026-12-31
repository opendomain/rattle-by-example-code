fn main() {
    let a = 1u8;
    let b = 2; // i32 unless something says otherwise
    let c = 1.5; // f64
    println!("{} {} {}", size_of_val(&a), size_of_val(&b), size_of_val(&c));
}
