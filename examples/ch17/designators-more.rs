macro_rules! twice {
    ($a:expr) => {
        $a * 2
    };
}

macro_rules! new_type {
    ($name:ident($inner:ty)) => {
        #[derive(Debug)]
        struct $name($inner);
    };
}

macro_rules! check {
    ($left:expr ; and $right:expr) => {
        println!(
            "{} and {} is {}",
            stringify!($left),
            stringify!($right),
            $left && $right
        )
    };
    ($left:expr ; or $right:expr) => {
        println!(
            "{} or {} is {}",
            stringify!($left),
            stringify!($right),
            $left || $right
        )
    };
}

new_type!(Cents(u32));

fn main() {
    println!("{}", twice!(1 + 1));
    println!("{:?}", Cents(5));
    check!(1 == 1 ; and 2 > 3);
    check!(true ; or false);
}
