macro_rules! getter {
    ($name:ident, $value:expr) => {
        fn $name() -> u32 {
            $value
        }
    };
}

macro_rules! show {
    ($e:expr) => {
        println!("{} = {}", stringify!($e), $e)
    };
    ($a:expr, $b:expr) => {
        show!($a);
        show!($b)
    };
}

getter!(price, 10);

fn main() {
    show!(price() * 3, 1 + 1);
}
