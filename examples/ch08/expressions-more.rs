fn parity(n: u32) -> &'static str {
    match n % 2 {
        0 => "even",
        _ => "odd",
    }
}

fn main() {
    let x = 5u32;
    let squared = {
        let doubled = x * 2;
        doubled * doubled / 4
    };
    let unit = {
        x + 1;
    };
    let chosen = if x > 3 { parity(x) } else { "small" };
    let found = 'search: {
        for n in [3, 7, 12] {
            if n > x {
                break 'search Some(n); // a labelled block can yield early
            }
        }
        None
    };
    println!("{squared} {unit:?} {chosen} {found:?}");
}
