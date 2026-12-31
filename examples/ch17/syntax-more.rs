// A rule is a pattern and what to write in its place.
macro_rules! pages {
    (none) => {
        0u32
    };
    (one ream) => {
        500u32
    };
    ($n:literal reams) => {
        $n * 500u32
    };
}

macro_rules! early {
    ($option:expr) => {
        match $option {
            Some(value) => value,
            None => return None, // returns from the function that uses the macro
        }
    };
}

fn first_char_upper(text: &str) -> Option<char> {
    let c = early!(text.chars().next());
    Some(c.to_ascii_uppercase())
}

fn main() {
    println!("{} {} {}", pages!(none), pages!(one ream), pages!(3 reams));
    println!("{:?} {:?}", first_char_upper("ada"), first_char_upper(""));
}
