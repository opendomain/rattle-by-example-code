fn apply_once<F: FnOnce() -> String>(f: F) -> String {
    f()
}

fn apply_twice<F: FnMut()>(mut f: F) {
    f();
    f();
}

fn map_all<F: Fn(u32) -> u32>(items: &mut [u32], f: F) {
    for item in items {
        *item = f(*item);
    }
}

fn main() {
    let owned = String::from("once");
    println!("{}", apply_once(move || owned));
    let mut n = 0;
    apply_twice(|| n += 5);
    let mut prices = [1, 2, 3];
    map_all(&mut prices, |p| p * n);
    println!("{n} {prices:?}");
}
