use std::fmt::Write;

fn title_case(s: &str) -> String {
    s.split_whitespace()
        .map(|word| {
            let mut letters = word.chars();
            match letters.next() {
                Some(first) => first.to_uppercase().chain(letters).collect(),
                None => String::new(),
            }
        })
        .collect::<Vec<String>>()
        .join(" ")
}

fn shorten(s: &str, limit: usize) -> String {
    match s.char_indices().nth(limit) {
        Some((byte, _)) => format!("{}…", &s[..byte]),
        None => s.to_string(),
    }
}

fn main() {
    let name = "crème brûlée menu";
    println!("{} bytes, {} chars", name.len(), name.chars().count());
    println!("{}", title_case(name));
    println!("{}", shorten(name, 8));
    println!("{:?}", name.get(0..3)); // None: byte 3 is inside 'è'

    let mut report = String::new();
    for (n, word) in name.split(' ').enumerate() {
        writeln!(report, "{}. {word}", n + 1).expect("writing to a String");
    }
    print!("{report}");

    let csv = "a4, 500 ,white";
    let fields: Vec<&str> = csv.split(',').map(str::trim).collect();
    println!("{fields:?}");
    println!("{:?}", csv.split_once(','));
    println!("{}", csv.replace(' ', ""));
}
