fn main() {
    let fixed = 1;
    let mut count = 0;
    count += fixed;
    println!("{fixed} {count}");
    // fixed += 1; // error[E0384]: cannot assign twice to immutable variable
}
