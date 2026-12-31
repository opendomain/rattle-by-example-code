use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Customer {
    name: String,
    orders: RefCell<Vec<Rc<Order>>>,
}

struct Order {
    cents: u32,
    customer: Weak<Customer>, // does not keep the customer alive
}

fn main() {
    let ada = Rc::new(Customer { name: "Ada".into(), orders: RefCell::new(Vec::new()) });
    let order = Rc::new(Order { cents: 250, customer: Rc::downgrade(&ada) });
    ada.orders.borrow_mut().push(Rc::clone(&order));

    println!("owners of the order: {}", Rc::strong_count(&order));
    match order.customer.upgrade() {
        Some(c) => println!("{} owes {}", c.name, order.cents),
        None => println!("no customer"),
    }

    drop(ada);
    println!("owners of the order: {}", Rc::strong_count(&order));
    println!("customer still there: {}", order.customer.upgrade().is_some());
}
