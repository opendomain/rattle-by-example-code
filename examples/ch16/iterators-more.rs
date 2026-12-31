struct Fibonacci {
    current: u64,
    next: u64,
}

impl Iterator for Fibonacci {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let value = self.current;
        self.current = self.next;
        self.next = value.checked_add(self.next)?; // stop rather than overflow
        Some(value)
    }
}

fn fibonacci() -> Fibonacci {
    Fibonacci { current: 0, next: 1 }
}

fn main() {
    println!("{:?}", fibonacci().take(10).collect::<Vec<_>>());
    println!("{:?}", fibonacci().skip(20).step_by(5).take(3).collect::<Vec<_>>());
    println!("{:?}", fibonacci().take_while(|&n| n < 100).filter(|n| n % 2 == 0).last());
    println!("{}", fibonacci().count());
}
