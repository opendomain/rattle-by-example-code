#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ledger {
    held: Vec<(u32, u32)>, // job, pages
    free: u32,
}

impl Ledger {
    pub fn with(free: u32) -> Ledger {
        Ledger { held: Vec::new(), free }
    }

    pub fn reserve(&mut self, job: u32, pages: u32) -> bool {
        if pages == 0 || pages > self.free || self.held.iter().any(|h| h.0 == job) {
            return false;
        }
        self.free -= pages;
        self.held.push((job, pages));
        true
    }

    pub fn cancel(&mut self, job: u32) -> bool {
        let Some(at) = self.held.iter().position(|h| h.0 == job) else {
            return false;
        };
        self.free += self.held.remove(at).1;
        true
    }

    pub fn free(&self) -> u32 {
        self.free
    }

    pub fn total(&self) -> u64 {
        u64::from(self.free) + self.held.iter().map(|h| u64::from(h.1)).sum::<u64>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_page_can_be_reserved_and_no_more() {
        let mut l = Ledger::with(5);
        assert!(l.reserve(1, 5));
        assert!(!l.reserve(2, 1));
        assert_eq!(l.free(), 0);
    }

    #[test]
    fn a_refusal_leaves_no_trace() {
        let mut l = Ledger::with(5);
        let before = l.clone();
        for (job, pages) in [(1, 0), (1, 6), (1, u32::MAX)] {
            assert!(!l.reserve(job, pages));
            assert_eq!(l, before);
        }
    }

    #[test]
    fn a_job_is_reserved_and_cancelled_once() {
        let mut l = Ledger::with(5);
        assert!(l.reserve(7, 2));
        assert!(!l.reserve(7, 1));
        assert!(l.cancel(7));
        assert!(!l.cancel(7));
        assert_eq!(l, Ledger::with(5));
    }

    #[test]
    fn pages_are_never_created_or_lost() {
        let mut l = Ledger::with(100);
        let mut seed = 7u32;
        for _ in 0..2_000 {
            seed = seed.wrapping_mul(48_271).wrapping_add(11);
            let (job, pages) = ((seed >> 8) % 6, (seed >> 16) % 40);
            if seed % 2 == 0 {
                l.reserve(job, pages);
            } else {
                l.cancel(job);
            }
            assert_eq!(l.total(), 100);
        }
    }
}

fn main() {
    let mut ledger = Ledger::with(10);
    println!("{} {}", ledger.reserve(1, 4), ledger.free());
    println!("{} {}", ledger.cancel(1), ledger.total());
}
