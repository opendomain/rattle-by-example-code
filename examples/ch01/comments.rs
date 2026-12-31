//! A tiny program about comments.

/// Returns the price in cents. This text appears in `cargo doc`.
fn price(pages: u32) -> u32 {
    pages * 10 // ten cents a page
}

fn main() {
    /* A block comment can hide part of a line. */
    println!("{}", price(/* pages = */ 3));
}
