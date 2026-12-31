use std::collections::BTreeMap;

macro_rules! map {
    ($($key:expr => $value:expr),* $(,)?) => {{
        let mut map = BTreeMap::new();
        $( map.insert($key, $value); )*
        map
    }};
}

macro_rules! count {
    () => { 0usize };
    ($head:tt $($tail:tt)*) => { 1usize + count!($($tail)*) }; // recursion
}

fn main() {
    let prices = map! {
        "flyer" => 12,
        "poster" => 250,
    };
    println!("{prices:?}");
    println!("{}", count!(a b c d));
    const SIZE: usize = count!(x y z);
    println!("{:?}", [0u8; SIZE]);
}
