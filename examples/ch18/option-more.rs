#[derive(Debug)]
struct Customer {
    name: &'static str,
    referrer: Option<&'static str>,
}

fn find(name: &str) -> Option<Customer> {
    match name {
        "ada" => Some(Customer { name: "ada", referrer: None }),
        "bo" => Some(Customer { name: "bo", referrer: Some("ada") }),
        _ => None,
    }
}

fn main() {
    for name in ["ada", "bo", "cy"] {
        let Some(customer) = find(name) else {
            println!("{name}: unknown");
            continue;
        };
        match customer.referrer {
            Some(other) => println!("{}: sent by {other}", customer.name),
            None => println!("{}: walked in", customer.name),
        }
    }
    println!("{}", find("ada").is_some_and(|c| c.referrer.is_none()));
}
