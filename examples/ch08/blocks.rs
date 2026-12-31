fn main() {
    let pages = 12;
    let price = {
        let rate = if pages > 10 { 8 } else { 10 };
        pages * rate // no semicolon
    };
    let nothing = {
        price; // the semicolon throws the value away
    };
    println!("{price} {nothing:?}");
}
