fn describe(items: &[i32]) -> String {
    match items {
        [] => "empty".into(),
        [only] => format!("one: {only}"),
        [first, second] => format!("pair {first} {second}"),
        [first, .., last] if first == last => format!("starts and ends with {first}"),
        [first, rest @ ..] => format!("{first} and {} more", rest.len()),
    }
}

fn main() {
    for items in [&[][..], &[5], &[1, 2], &[7, 0, 7], &[1, 2, 3, 4]] {
        println!("{}", describe(items));
    }
}
