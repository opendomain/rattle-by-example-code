/// Price in cents for `pages` pages.
///
/// # Examples
/// Three pages cost thirty cents.
pub fn price(pages: u32) -> u32 {
    pages.saturating_mul(10)
}

fn main() {
    println!("{}", price(3));
}
