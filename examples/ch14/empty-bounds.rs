trait Recyclable {}

struct Paper;
struct Toner;

impl Recyclable for Paper {}

fn bin<T: Recyclable>(_item: &T) -> &'static str {
    "into the green bin"
}

fn main() {
    println!("{}", bin(&Paper));
    // bin(&Toner); // error[E0277]: `Toner: Recyclable` is not satisfied
    let _ = Toner;
}
