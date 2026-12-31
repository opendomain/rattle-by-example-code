macro_rules! op_test {
    ($name:ident, $op:tt, $a:expr, $b:expr, $want:expr) => {
        fn $name() {
            assert_eq!($a $op $b, $want);
            println!("{} ok", stringify!($name));
        }
    };
}

op_test!(add, +, 2, 3, 5);
op_test!(mul, *, 2, 3, 6);

fn main() {
    add();
    mul();
}
