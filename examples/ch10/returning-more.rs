fn counter() -> impl FnMut() -> u32 {
    let mut n = 0;
    move || {
        n += 1;
        n
    }
}

fn discounts() -> Vec<(&'static str, Box<dyn Fn(u32) -> u32>)> {
    let off = |percent: u32| Box::new(move |cents: u32| cents - cents * percent / 100);
    vec![("none", off(0)), ("member", off(10)), ("staff", off(50))]
}

fn main() {
    let (mut a, mut b) = (counter(), counter());
    println!("{} {} {}", a(), a(), b()); // each has its own `n`
    for (name, price) in discounts() {
        println!("{name}: {}", price(400));
    }
}
