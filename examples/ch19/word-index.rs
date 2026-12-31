use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct Index {
    words: BTreeMap<String, BTreeSet<usize>>,
}

impl Index {
    fn add(&mut self, line: usize, text: &str) {
        let words = text
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.len() > 2);
        for word in words {
            self.words.entry(word.to_lowercase()).or_default().insert(line);
        }
    }

    fn lines(&self, word: &str) -> impl Iterator<Item = usize> + '_ {
        self.words.get(&word.to_lowercase()).into_iter().flatten().copied()
    }

    fn both(&self, a: &str, b: &str) -> Vec<usize> {
        let second: BTreeSet<usize> = self.lines(b).collect();
        self.lines(a).filter(|n| second.contains(n)).collect()
    }

    fn starting_with<'a>(&'a self, prefix: &'a str) -> impl Iterator<Item = &'a str> {
        self.words
            .range(prefix.to_string()..)
            .map(|(word, _)| word.as_str())
            .take_while(move |word| word.starts_with(prefix))
    }
}

fn main() {
    let text = "Print the menu in colour.\nThe poster: colour, A3.\nMenus, posted on Friday.";
    let mut index = Index::default();
    for (number, line) in text.lines().enumerate() {
        index.add(number + 1, line);
    }
    println!("{:?}", index.lines("COLOUR").collect::<Vec<_>>());
    println!("{:?}", index.both("colour", "menu"));
    println!("{:?}", index.lines("glitter").next());
    println!("{:?}", index.starting_with("po").collect::<Vec<_>>());
}
