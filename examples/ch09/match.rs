fn kind(code: u16) -> &'static str {
    match code {
        200 => "ok",
        301 | 302 => "moved",
        400..=499 => "client error",
        _ => "other",
    }
}

fn main() {
    for code in [200, 302, 404, 500] {
        println!("{}", kind(code));
    }
}
