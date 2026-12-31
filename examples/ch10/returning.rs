fn adder(by: u32) -> impl Fn(u32) -> u32 {
    move |n| n.saturating_add(by)
}

fn pick(double: bool) -> Box<dyn Fn(u32) -> u32> {
    if double { Box::new(|n| n * 2) } else { Box::new(adder(1)) }
}

fn main() {
    println!("{} {} {}", adder(5)(1), pick(true)(21), pick(false)(21));
}
