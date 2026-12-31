use std::fmt::Display;

struct Label<T>(T);

impl<T> Label<T> {
    fn into_inner(self) -> T {
        self.0
    }
}

impl<T: Display> Label<T> {
    fn boxed(&self) -> String {
        format!("[{}]", self.0)
    }
}

impl Label<f64> {
    fn rounded(&self) -> i64 {
        self.0.round() as i64
    }
}

fn main() {
    println!("{}", Label("fragile").boxed());
    println!("{}", Label(2.6).rounded());
    println!("{:?}", Label(vec![1]).into_inner()); // a Vec has no Display, so no `boxed`
}
