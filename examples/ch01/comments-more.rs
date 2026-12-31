//! Prices for a small print shop.
//!
//! The first lines, starting `//!`, describe the whole file.

/// Cents for one page. Colour costs more because toner does.
///
/// Documentation comments use Markdown, so `code` is shown as code.
fn page_price(colour: bool) -> u32 {
    if colour { 25 } else { 10 }
}

fn main() {
    // A line comment: everything to the end of the line is ignored.
    let pages = 4;

    /*
     * A block comment may span lines.
     * /* Block comments nest, */ so you can comment out code that has one.
     */
    let total = pages * page_price(/* colour: */ true);

    println!("{total}");
    println!("// inside a string, this is ordinary text");
}
