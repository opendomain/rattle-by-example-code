fn main() {
    let kind;
    let pages = 12;
    if pages > 10 {
        kind = "large";
    } else {
        kind = "small";
    }
    println!("{kind}");
}
