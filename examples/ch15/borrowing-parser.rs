struct Words<'text> {
    rest: &'text str,
}

impl<'text> Words<'text> {
    fn new(text: &'text str) -> Self {
        Words { rest: text }
    }

    /// The result borrows from the text, not from the parser.
    fn next_word(&mut self) -> Option<&'text str> {
        let trimmed = self.rest.trim_start();
        if trimmed.is_empty() {
            return None;
        }
        let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        let (word, rest) = trimmed.split_at(end);
        self.rest = rest;
        Some(word)
    }
}

#[derive(Debug)]
struct Setting<'a> {
    key: &'a str,
    value: &'a str,
}

fn settings(text: &str) -> impl Iterator<Item = Setting<'_>> {
    text.lines().filter_map(|line| {
        let (key, value) = line.split_once('=')?;
        Some(Setting { key: key.trim(), value: value.trim() })
    })
}

fn main() {
    let text = String::from("copies = 3\n# a comment\npaper = A4");
    let first;
    {
        let mut words = Words::new(&text);
        first = words.next_word();
        println!("{:?}", words.next_word());
    } // the parser is gone; `first` still borrows from `text`
    println!("{first:?}");

    for s in settings(&text) {
        println!("{}: {}", s.key, s.value);
    }
}
