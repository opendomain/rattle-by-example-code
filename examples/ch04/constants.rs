const PAGE_CENTS: u32 = 10;
static SHOP: &str = "Corner Print";

const fn price(pages: u32) -> u32 {
    pages * PAGE_CENTS
}

const TEN: u32 = price(10); // computed while compiling

fn main() {
    println!("{SHOP}: {TEN}");
}
