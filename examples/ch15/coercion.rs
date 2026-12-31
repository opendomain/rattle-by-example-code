fn shorter<'short, 'long: 'short>(long: &'long str, short: &'short str) -> &'short str {
    if long.len() > short.len() { long } else { short }
}

static NAME: &str = "Corner Print"; // lasts for the whole program

fn main() {
    let local = String::from("kiosk");
    let chosen = shorter(NAME, &local); // `'static` shrinks to fit `local`
    println!("{chosen}");
}
