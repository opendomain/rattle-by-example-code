fn give_up(why: &str) -> ! {
    panic!("{why}")
}

fn main() {
    let pages: Option<u8> = Some(3);
    let n = match pages {
        Some(n) => n,
        None => give_up("no pages"),
    };
    println!("{n}");
}
