struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {
        println!("cleaning up");
    }
}

fn risky(n: u32) -> u32 {
    let _guard = Guard;
    if n == 0 {
        panic!("zero");
    }
    100 / n
}

fn main() {
    std::panic::set_hook(Box::new(|_| {})); // keep the output quiet
    for n in [4, 0] {
        match std::panic::catch_unwind(|| risky(n)) {
            Ok(v) => println!("got {v}"),
            Err(_) => println!("caught a panic"),
        }
    }
}
