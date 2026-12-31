mod percent {
    #[derive(Debug, Clone, Copy)]
    pub struct Percent(u8); // private: always 0..=100

    impl Percent {
        pub fn new(n: u8) -> Option<Percent> {
            (n <= 100).then_some(Percent(n))
        }
        pub fn off(self, cents: u32) -> u32 {
            let kept = u64::from(cents) * u64::from(100 - self.0) / 100;
            kept as u32 // never more than `cents`
        }
    }
}

use percent::Percent;

fn main() {
    println!("{:?}", Percent::new(101));
    if let Some(sale) = Percent::new(25) {
        println!("{sale:?} {} {}", sale.off(1_000), sale.off(u32::MAX));
    }
}
