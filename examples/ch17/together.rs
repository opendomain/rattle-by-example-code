fn price(pages: u32, colour: bool) -> Option<u32> {
    pages.checked_mul(if colour { 25 } else { 10 })
}

macro_rules! cases {
    ($function:ident { $( ($($arg:expr),*) => $want:expr ),+ $(,)? }) => {{
        let mut failures = 0;
        $(
            let got = $function($($arg),*);
            let verdict = if got == $want { "ok  " } else { failures += 1; "FAIL" };
            println!(
                "{verdict} line {:>2}: {}({}) = {got:?}",
                line!(),
                stringify!($function),
                stringify!($($arg),*),
            );
        )+
        failures
    }};
}

fn main() {
    let failures = cases!(price {
        (0, false) => Some(0),
        (3, false) => Some(30),
        (3, true) => Some(75),
        (u32::MAX, true) => None,
    });
    println!("{failures} failed");
}
