struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some(self.0 + 1)
    }
}

fn main() {
    println!("{:?}", Countdown(3).collect::<Vec<_>>());
    println!("{}", Countdown(4).filter(|n| n % 2 == 0).sum::<u32>());
}
