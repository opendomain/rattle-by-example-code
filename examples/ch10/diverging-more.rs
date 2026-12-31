fn main() {
    let mut total = 0u32;
    for word in ["3", "four", "5"] {
        let n: u32 = match word.parse() {
            Ok(n) => n,
            Err(_) => continue, // type `!`, so both arms agree
        };
        total += n;
    }
    println!("{total}");
}
