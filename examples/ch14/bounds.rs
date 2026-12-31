use std::fmt::{Debug, Display};

fn show<T>(item: &T)
where
    T: Debug + Display,
{
    println!("{item} / {item:?}");
}

fn main() {
    show(&5);
    show(&"ada");
}
