fn shipping(cents: u32, member: bool) -> u32 {
    let base = if cents >= 5_000 { 0 } else { 495 };
    if member && base > 0 {
        base / 2
    } else {
        base
    }
}

fn main() {
    for (cents, member) in [(100, false), (100, true), (9_000, false)] {
        println!("{cents} {member}: {}", shipping(cents, member));
    }
}
