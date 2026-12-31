macro_rules! largest {
    ($first:expr $(, $rest:expr)* $(,)?) => {{
        let max = $first;
        $( let max = if $rest > max { $rest } else { max }; )*
        max
    }};
}

fn main() {
    println!("{}", largest!(3));
    println!("{}", largest!(3, 9, 4,));
}
