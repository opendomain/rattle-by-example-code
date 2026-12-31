use std::fmt;

struct Queue(Vec<&'static str>);

impl fmt::Display for Queue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[")?;
        for (position, name) in self.0.iter().enumerate() {
            if position > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{position}: {name}")?;
        }
        write!(f, "]")
    }
}

fn main() {
    println!("{}", Queue(vec![]));
    println!("{}", Queue(vec!["ada"]));
    println!("{}", Queue(vec!["ada", "bo", "cy"]));
}
