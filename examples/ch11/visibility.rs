mod shop {
    pub mod counter {
        pub fn greet() -> String {
            format!("{} {}", word(), super::name())
        }
        fn word() -> &'static str {
            "welcome to"
        }
    }

    pub(crate) fn name() -> &'static str {
        "Corner Print"
    }
}

fn main() {
    println!("{}", shop::counter::greet());
}
