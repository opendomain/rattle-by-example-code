struct Order {
    customer: Option<Customer>,
}
struct Customer {
    address: Option<Address>,
}
struct Address {
    city: Option<String>,
}

fn city(order: &Order) -> Option<&str> {
    order.customer.as_ref()?.address.as_ref()?.city.as_deref()
}

fn main() {
    let full = Order {
        customer: Some(Customer {
            address: Some(Address { city: Some("York".into()) }),
        }),
    };
    let bare = Order { customer: Some(Customer { address: None }) };
    println!("{:?} {:?}", city(&full), city(&bare));
    println!("{:?}", city(&Order { customer: None }));
}
