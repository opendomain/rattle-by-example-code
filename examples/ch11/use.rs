mod print {
    pub mod queue {
        pub fn len() -> usize {
            self::initial().len()
        }
        fn initial() -> [u8; 3] {
            [1, 2, 3]
        }
    }
    pub fn report() -> String {
        format!("{} jobs", queue::len())
    }
}

use print::report as summary;

fn main() {
    println!("{}", summary());
}
