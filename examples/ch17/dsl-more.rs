macro_rules! calc {
    ($value:expr;) => {
        $value
    };
    ($value:expr; then add $n:literal $($rest:tt)*) => {
        calc!($value + $n; $($rest)*)
    };
    ($value:expr; then times $n:literal $($rest:tt)*) => {
        calc!(($value) * $n; $($rest)*)
    };
    (start $n:literal $($rest:tt)*) => {
        calc!($n; $($rest)*)
    };
}

fn main() {
    println!("{}", calc!(start 2 then add 3 then times 10));
    println!("{}", calc!(start 5 then times 5 then add 1));
}
