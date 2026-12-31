/// Page numbers of a booklet in the order they are printed, two to a side.
struct Booklet {
    low: u32,
    high: u32,
    front: bool,
}

impl Booklet {
    /// `pages` is rounded up to a multiple of four.
    fn new(pages: u32) -> Booklet {
        Booklet { low: 1, high: pages.div_ceil(4) * 4, front: true }
    }
}

impl Iterator for Booklet {
    type Item = (u32, u32);

    fn next(&mut self) -> Option<(u32, u32)> {
        if self.low > self.high {
            return None;
        }
        let side = if self.front {
            (self.high, self.low)
        } else {
            (self.low, self.high)
        };
        self.low += 1;
        self.high -= 1;
        self.front = !self.front;
        Some(side)
    }
}

fn main() {
    for (number, (left, right)) in Booklet::new(8).enumerate() {
        println!("side {}: {left:>2} | {right:>2}", number + 1);
    }
    println!("{}", Booklet::new(10).count());
    println!("{:?}", Booklet::new(16).step_by(2).map(|s| s.0).collect::<Vec<_>>());
    println!("{}", Booklet::new(12).all(|(a, b)| a + b == 13));
}
