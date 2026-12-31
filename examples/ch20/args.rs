fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => println!("usage: price <pages>"),
        [pages] => match pages.parse::<u32>() {
            Ok(n) => println!("{} cents", n.saturating_mul(10)),
            Err(_) => println!("not a number"),
        },
        _ => println!("too many arguments"),
    }
}
