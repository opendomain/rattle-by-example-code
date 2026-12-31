mod inventory {
    pub mod paper {
        pub fn count() -> u32 {
            500
        }
        pub fn weight() -> u32 {
            80
        }
    }
    pub mod ink {
        pub fn count() -> u32 {
            12
        }
    }
    pub use paper::weight; // callers need not know where it lives
}

use inventory::{ink, paper::count as sheets, weight};

fn count() -> u32 {
    self::sheets() + ink::count()
}

fn main() {
    println!("{} {} {}", count(), sheets(), weight());
}
