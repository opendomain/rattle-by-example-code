#[derive(Debug)]
struct Shop {
    open: bool,
    visitors: u32,
}

fn main() {
    let mut shop = Shop { open: true, visitors: 0 };

    let mut enter = || shop.visitors += 1; // borrows only the field it uses
    enter();
    println!("{}", shop.open); // another field is still free
    enter();

    let limit = 2;
    let full = |s: &Shop| s.visitors >= limit;
    println!("{} {shop:?}", full(&shop));

    let ledger = vec![1, 2, 3];
    let consume = move || ledger.into_iter().sum::<u32>();
    println!("{}", consume()); // callable once: it gives the vector away
}
