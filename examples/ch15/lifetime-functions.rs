// The result borrows from `text` only, so `marker` may be short-lived.
fn after<'a>(text: &'a str, marker: &str) -> &'a str {
    match text.find(marker) {
        Some(at) => &text[at + marker.len()..],
        None => "",
    }
}

fn pick<'a>(first: &'a u32, second: &'a u32, take_first: bool) -> &'a u32 {
    if take_first { first } else { second }
}

fn main() {
    let line = String::from("owner=ada");
    let found;
    {
        let marker = String::from("=");
        found = after(&line, &marker);
    } // `marker` is gone; `found` is still good
    println!("{found}");
    println!("{}", pick(&1, &2, false));
}
