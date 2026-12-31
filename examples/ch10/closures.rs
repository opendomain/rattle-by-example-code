fn main() {
    let rate = 10;
    let price = |pages: u32| pages * rate; // borrows `rate`
    println!("{}", price(3));

    let mut count = 0;
    let mut tick = || count += 1; // borrows mutably
    tick();
    tick();
    println!("{count}");

    let name = String::from("ada");
    let greet = move || format!("hello {name}"); // owns `name`
    println!("{}", greet());
}
