// One file standing in for two crates: the module is the "library".
mod pricing {
    //! Everything public here is what a user of the library may rely on.

    pub const PAGE: u32 = 10;

    /// Cents for a job, or `None` if it does not fit in a `u32`.
    pub fn cost(pages: u32, copies: u32) -> Option<u32> {
        pages.checked_mul(copies)?.checked_mul(PAGE)
    }
}

// The "program": it parses, calls and prints, and decides nothing.
fn main() {
    for (pages, copies) in [(3, 2), (u32::MAX, 2)] {
        match pricing::cost(pages, copies) {
            Some(cents) => println!("{cents} cents"),
            None => println!("order too large"),
        }
    }
}
