struct Pages(u32);
struct Cents(u32);

fn price(pages: Pages) -> Cents {
    Cents(pages.0.saturating_mul(10))
}

fn main() {
    println!("{}", price(Pages(7)).0);
    // price(Cents(7)); // error[E0308]: mismatched types
}
