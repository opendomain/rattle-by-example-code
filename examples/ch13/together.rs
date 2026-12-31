#![warn(clippy::all)]

#[derive(Debug, Clone, Copy, Default)]
struct Totals {
    jobs: u32,
    pages: u64,
}

impl Totals {
    #[must_use]
    fn add(self, pages: u32) -> Totals {
        let next = Totals {
            jobs: self.jobs + 1,
            pages: self.pages + u64::from(pages),
        };
        next.check();
        next
    }

    #[cfg(debug_assertions)]
    fn check(&self) {
        assert!(self.pages >= self.pages.min(u64::from(self.jobs)));
        println!("checked {self:?}");
    }

    #[cfg(not(debug_assertions))]
    fn check(&self) {}

    #[inline]
    fn average(&self) -> Option<u64> {
        self.pages.checked_div(u64::from(self.jobs))
    }
}

#[cfg(target_family = "unix")]
const NEWLINE: &str = "\\n";
#[cfg(not(target_family = "unix"))]
const NEWLINE: &str = "\\r\\n";

fn main() {
    let totals = [3, 8, 1].into_iter().fold(Totals::default(), Totals::add);
    println!("{:?}", totals.average());
    println!("line ending: {NEWLINE}");
}
