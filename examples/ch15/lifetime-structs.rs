#[derive(Debug)]
struct Words<'a> {
    rest: &'a str,
}

impl<'a> Words<'a> {
    fn next_word(&mut self) -> Option<&'a str> {
        let trimmed = self.rest.trim_start();
        if trimmed.is_empty() {
            return None;
        }
        let end = trimmed.find(' ').unwrap_or(trimmed.len());
        let (word, rest) = trimmed.split_at(end);
        self.rest = rest;
        Some(word) // borrows from the original text, not from `self`
    }
}

#[derive(Debug)]
enum Token<'a> {
    Word(&'a str),
    Number(u32),
}

fn main() {
    let text = String::from("print 3 posters");
    let mut words = Words { rest: &text };
    while let Some(word) = words.next_word() {
        let token = word.parse().map(Token::Number).unwrap_or(Token::Word(word));
        println!("{token:?}");
    }
}
