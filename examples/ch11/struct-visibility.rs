mod money {
    #[derive(Debug)]
    pub struct Cents {
        value: u32,
    }

    impl Cents {
        pub fn new(value: u32) -> Option<Cents> {
            (value <= 100_000).then_some(Cents { value })
        }
    }
}

fn main() {
    println!("{:?}", money::Cents::new(5));
    println!("{:?}", money::Cents::new(500_000));
}
