static NAME: &str = "Corner Print";

fn keep<T: std::fmt::Debug + 'static>(item: T) {
    println!("{item:?}");
}

fn first_word(s: &str) -> &str {
    s.split(' ').next().unwrap_or("")
}

fn main() {
    keep(NAME);
    keep(String::from("owned"));
    println!("{}", first_word(NAME));
}
