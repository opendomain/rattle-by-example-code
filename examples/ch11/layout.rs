mod orders {
    pub mod model {
        #[derive(Debug)]
        pub struct Order {
            pub id: u32,
            pub pages: u32,
        }
    }

    pub mod pricing {
        use super::model::Order;

        pub fn cents(order: &Order) -> u64 {
            u64::from(order.pages) * 10
        }
    }

    pub mod report {
        use super::{model::Order, pricing};
        use std::fmt::Write as _;

        pub fn text(orders: &[Order]) -> String {
            let mut out = String::new();
            for o in orders {
                let _ = writeln!(out, "#{} {}", o.id, pricing::cents(o));
            }
            out
        }
    }

    pub use model::Order;
    pub use report::text as report;
}

use orders::Order;

fn main() {
    let day = [Order { id: 1, pages: 12 }, Order { id: 2, pages: 3 }];
    print!("{}", orders::report(&day));
    println!("{}", orders::pricing::cents(&day[0]));
}
