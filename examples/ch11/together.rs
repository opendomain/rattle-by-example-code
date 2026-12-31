mod shop {
    pub use self::counter::Counter;

    mod prices {
        pub(super) const PAGE: u32 = 10;

        pub(super) fn quote(pages: u32) -> Option<u32> {
            pages.checked_mul(PAGE)
        }
    }

    mod ledger {
        #[derive(Default)]
        pub(super) struct Ledger {
            entries: Vec<(u32, u32)>,
        }

        impl Ledger {
            pub(super) fn record(&mut self, job: u32, cents: u32) {
                self.entries.push((job, cents));
            }
            pub(super) fn takings(&self) -> u64 {
                self.entries.iter().map(|&(_, c)| u64::from(c)).sum()
            }
            pub(super) fn find(&self, job: u32) -> Option<u32> {
                self.entries.iter().find(|e| e.0 == job).map(|e| e.1)
            }
        }
    }

    mod counter {
        use super::ledger::Ledger;
        use super::prices;

        /// The only type the outside world sees.
        #[derive(Default)]
        pub struct Counter {
            ledger: Ledger,
            next: u32,
        }

        impl Counter {
            pub fn sell(&mut self, pages: u32) -> Option<u32> {
                let cents = prices::quote(pages)?;
                self.next += 1;
                self.ledger.record(self.next, cents);
                Some(self.next)
            }
            pub fn receipt(&self, job: u32) -> Option<String> {
                self.ledger.find(job).map(|c| format!("job {job}: {c} cents"))
            }
            pub fn takings(&self) -> u64 {
                self.ledger.takings()
            }
        }
    }
}

use shop::Counter;

fn main() {
    let mut counter = Counter::default();
    let first = counter.sell(3);
    let second = counter.sell(u32::MAX);
    println!("{first:?} {second:?}");
    println!("{:?}", first.and_then(|job| counter.receipt(job)));
    println!("{:?}", counter.receipt(99));
    println!("{}", counter.takings());
    // shop::prices::PAGE;           // error: module `prices` is private
}
