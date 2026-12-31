mod even {
    pub struct Even(u8);

    impl Even {
        pub fn new() -> Even {
            Even(0)
        }
        pub fn next(&mut self) {
            self.0 = self.0.wrapping_add(2); // 254 wraps to 0, which is even
        }
        pub fn get(&self) -> u8 {
            self.0
        }
    }
}

fn main() {
    let mut n = even::Even::new();
    n.next();
    println!("{}", n.get());
}
