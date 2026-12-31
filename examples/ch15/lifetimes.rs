fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

struct Excerpt<'a> {
    text: &'a str,
}

impl<'a> Excerpt<'a> {
    fn head(&self) -> &'a str {
        &self.text[..self.text.find(' ').unwrap_or(self.text.len())]
    }
}

fn main() {
    let a = String::from("poster run");
    println!("{}", longer(&a, "flyer"));
    println!("{}", Excerpt { text: &a }.head());
}
