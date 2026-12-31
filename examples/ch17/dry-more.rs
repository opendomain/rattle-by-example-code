trait Describe {
    fn describe(&self) -> String;
}

macro_rules! describe_numbers {
    ($($t:ty),+) => {
        $(
            impl Describe for $t {
                fn describe(&self) -> String {
                    format!("{} is a {}", self, stringify!($t))
                }
            }
        )+
    };
}

describe_numbers!(u8, u32, i64, f64);

fn main() {
    println!("{}", 7u8.describe());
    println!("{}", 7u32.describe());
    println!("{}", (-7i64).describe());
    println!("{}", 7.5.describe());
}
