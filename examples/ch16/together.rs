use std::fmt;

trait Step: fmt::Display {
    fn apply(&self, text: &str) -> String;

    /// Most steps change something; a step may say it did not.
    fn changes(&self, text: &str) -> bool {
        self.apply(text) != text
    }
}

struct Trim;
struct Upper;
#[derive(Clone)]
struct Wrap {
    width: usize,
}

impl Step for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}
impl fmt::Display for Trim {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("trim")
    }
}

impl Step for Upper {
    fn apply(&self, text: &str) -> String {
        text.to_uppercase()
    }
}
impl fmt::Display for Upper {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("upper")
    }
}

impl Step for Wrap {
    fn apply(&self, text: &str) -> String {
        let mut out = String::new();
        let mut column = 0;
        for word in text.split(' ') {
            if column > 0 && column + 1 + word.len() > self.width {
                out.push('\n');
                column = 0;
            } else if column > 0 {
                out.push(' ');
                column += 1;
            }
            out.push_str(word);
            column += word.len();
        }
        out
    }
}
impl fmt::Display for Wrap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "wrap at {}", self.width)
    }
}

struct Pipeline(Vec<Box<dyn Step>>);

impl Pipeline {
    fn run(&self, input: &str) -> String {
        self.0.iter().fold(input.to_string(), |text, step| {
            println!("  {step}: {}", if step.changes(&text) { "changed" } else { "as it was" });
            step.apply(&text)
        })
    }
}

fn main() {
    let narrow = Wrap { width: 12 };
    let pipeline = Pipeline(vec![
        Box::new(Trim),
        Box::new(Upper),
        Box::new(narrow.clone()),
        Box::new(Trim),
    ]);
    println!("{}", pipeline.run("  open late on fridays and saturdays  "));
    println!("width was {}", narrow.width);
}
