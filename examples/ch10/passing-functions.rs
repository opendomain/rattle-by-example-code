#[derive(Debug, Clone, Copy)]
enum Op {
    Add(u32),
    Times(u32),
}

impl Op {
    fn apply(self, n: u32) -> u32 {
        match self {
            Op::Add(k) => n.saturating_add(k),
            Op::Times(k) => n.saturating_mul(k),
        }
    }
}

fn double(n: u32) -> u32 {
    n * 2
}

fn twice(f: impl Fn(u32) -> u32, n: u32) -> u32 {
    f(f(n))
}

fn main() {
    let pointer: fn(u32) -> u32 = double;
    let step = 3;
    let stored: Vec<Box<dyn Fn(u32) -> u32>> =
        vec![Box::new(double), Box::new(move |n| n + step)];
    let data = [Op::Add(3), Op::Times(10)];

    println!("{}", twice(pointer, 5));
    println!("{}", twice(|n| n + step, 5));
    println!("{}", stored.iter().fold(5, |n, f| f(n)));
    println!("{}", data.iter().fold(5, |n, op| op.apply(n)));
    println!("{data:?}");
}
