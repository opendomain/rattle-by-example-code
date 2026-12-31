trait Device {
    fn name(&self) -> String;
    fn status(&self) -> String {
        format!("{}: ready", self.name()) // a default method
    }
}

struct Printer;

impl Device for Printer {
    fn name(&self) -> String {
        "printer".to_string()
    }
}

fn main() {
    println!("{}", Printer.status());
}
