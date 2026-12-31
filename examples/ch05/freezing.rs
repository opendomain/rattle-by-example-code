fn main() {
    let mut total = 5;
    {
        let total = total; // a frozen copy of the name
        println!("{total}");
    }
    total += 1;
    println!("{total}");
}
