use std::rc::Rc;

fn main() {
    let price_list = Rc::new(vec![10, 25]);
    let kiosk = Rc::clone(&price_list);
    println!("{} {:?}", Rc::strong_count(&price_list), kiosk);
    drop(kiosk);
    println!("{}", Rc::strong_count(&price_list));
}
