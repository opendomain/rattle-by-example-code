//! Prices and receipts for a print shop.

/// The price of one page, in cents.
pub const PAGE: u32 = 10;

/// Returns the price of `pages` pages at [`PAGE`] each.
///
/// # Errors
/// Returns `None` if the price does not fit in a `u32`.
///
/// # Examples
/// ```
/// assert_eq!(pricing::cost(3), Some(30));
/// ```
pub fn cost(pages: u32) -> Option<u32> {
    pages.checked_mul(PAGE)
}

#[doc(hidden)] // public for the tests, not part of the interface
pub fn internal_rate() -> u32 {
    PAGE
}

fn main() {
    println!("{:?} {}", cost(3), internal_rate());
}
