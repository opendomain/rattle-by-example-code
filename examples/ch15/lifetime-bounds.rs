use std::fmt::Debug;

#[derive(Debug)]
struct Holder<'a, T: Debug + 'a>(&'a T);

trait Describe {
    fn describe(&self) -> String;
}

impl<'a, T: Debug> Describe for Holder<'a, T> {
    fn describe(&self) -> String {
        format!("holding {:?}", self.0)
    }
}

fn print_all<'a>(items: &[&'a dyn Describe]) {
    for item in items {
        println!("{}", item.describe());
    }
}

fn main() {
    let number = 4;
    let text = "poster";
    let a = Holder(&number);
    let b = Holder(&text);
    print_all(&[&a, &b]);
    println!("{a:?}");
}
