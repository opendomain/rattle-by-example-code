macro_rules! order {
    ($($qty:literal x $item:literal at $cents:literal;)*) => {{
        let mut total: u32 = 0;
        $(
            println!("{} x {}", $qty, $item);
            total += $qty * $cents;
        )*
        total
    }};
}

fn main() {
    let total = order! {
        2 x "poster" at 250;
        10 x "flyer" at 12;
    };
    println!("total {total}");
}
