// `print!` leaves the cursor where it is; `println!` ends the line.
fn banner(shop: &str) {
    let line = "=".repeat(shop.len() + 4);
    println!("{line}");
    println!("| {shop} |");
    println!("{line}");
}

fn main() {
    banner("Corner Print");
    print!("open");
    print!(" from nine");
    println!(" to five");
    println!(); // an empty line
    eprintln!("this goes to standard error");
    println!("two\nlines and a\ttab, \"quoted\"");
}
