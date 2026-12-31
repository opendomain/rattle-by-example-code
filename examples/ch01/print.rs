fn main() {
    let (owner, pages) = ("ada", 7);
    println!("{owner} printed {pages} pages");
    println!("{0} and {1}, then {0}", "cyan", "magenta");
    println!("|{owner:<8}|{pages:>4}|{pages:04}|");
    println!("{:.2} euros", 7.0 / 3.0);
    println!("hex {pages:x}, binary {pages:08b}");
}
