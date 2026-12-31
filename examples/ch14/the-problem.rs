struct Pair(i32, i32);

trait Holds<A, B> {
    fn holds(&self, a: &A, b: &B) -> bool;
    fn first(&self) -> A;
}

impl Holds<i32, i32> for Pair {
    fn holds(&self, a: &i32, b: &i32) -> bool {
        self.0 == *a && self.1 == *b
    }
    fn first(&self) -> i32 {
        self.0
    }
}

// Never uses `B`, yet must name it.
fn head<A: std::fmt::Display, B, C: Holds<A, B>>(c: &C) -> String {
    c.first().to_string()
}

fn main() {
    let pair = Pair(3, 10);
    println!("{} {}", pair.holds(&3, &10), head(&pair));
}
