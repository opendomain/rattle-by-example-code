fn main() {
    println!("{}", 0.1 + 0.2 == 0.3);
    println!("{:.17}", 0.1 + 0.2);
    let nan = f64::NAN;
    println!("{}", nan == nan);
}
