fn parse_line(line: &str) -> Option<(&str, u32)> {
    let Some((name, rest)) = line.split_once(':') else {
        return None;
    };
    let Ok(pages) = rest.trim().parse() else {
        return None;
    };
    Some((name, pages))
}

fn main() {
    let mut lines = ["ada: 3", "bo", "cy: many", "di: 12"].into_iter();
    while let Some(line) = lines.next() {
        if let Some((name, pages @ 1..)) = parse_line(line) {
            println!("{name} wants {pages}");
        } else {
            println!("skipped '{line}'");
        }
    }
}
