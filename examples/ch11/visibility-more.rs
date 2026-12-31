mod shop {
    fn secret() -> u32 {
        41
    }

    pub mod back_office {
        pub fn audit() -> u32 {
            super::secret() + 1 // a child may use its parent's private items
        }
        pub(super) fn keys() -> &'static str {
            "for the shop only"
        }
        pub mod safe {
            pub(in crate::shop) fn combination() -> u32 {
                1234
            }
        }
    }

    pub fn open() -> String {
        format!("{}: {}", back_office::keys(), back_office::safe::combination())
    }
}

fn main() {
    println!("{}", shop::back_office::audit());
    println!("{}", shop::open());
    // shop::secret();           // error[E0603]: function `secret` is private
}
