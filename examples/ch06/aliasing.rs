type Pages = u8;
type Result<T> = std::result::Result<T, String>;

fn check(pages: Pages) -> Result<Pages> {
    if pages > 0 { Ok(pages) } else { Err("empty job".into()) }
}

fn main() {
    println!("{:?} {:?}", check(2), check(0));
}
