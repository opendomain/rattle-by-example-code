#[derive(Debug)]
struct Customer {
    name: String,
}

impl Customer {
    fn new(name: impl Into<String>) -> Self {
        Customer { name: name.into() }
    }
}

struct Celsius(f64);
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

fn main() {
    println!("{:?}", Customer::new("ada"));
    println!("{}", Customer::new(String::from("bo")).name);
    let body: Fahrenheit = Celsius(37.0).into();
    println!("{:.1}", body.0);
    let bytes: Vec<u8> = "hi".into(); // the library has many of these
    println!("{bytes:?}");
}
