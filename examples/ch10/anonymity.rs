fn apply<F: Fn()>(f: F) {
    f();
}

struct Button<F: Fn(u32) -> String> {
    label: F,
}

impl<F: Fn(u32) -> String> Button<F> {
    fn press(&self, n: u32) {
        println!("{}", (self.label)(n));
    }
}

fn main() {
    let x = 7;
    apply(move || println!("{x}"));
    apply(|| println!("another type"));
    Button { label: |n| format!("pressed {n} times") }.press(2);
    println!("{}", size_of_val(&move || x)); // a closure is as big as what it holds
}
