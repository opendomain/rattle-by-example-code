fn size(pages: u8) -> &'static str {
    if pages == 0 {
        "empty"
    } else if pages < 10 {
        "small"
    } else {
        "large"
    }
}

fn main() {
    println!("{} {} {}", size(0), size(3), size(30));
}
