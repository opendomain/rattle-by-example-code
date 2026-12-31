unsafe extern "C" {
    safe fn abs(x: i32) -> i32; // we vouch that any input but i32::MIN is fine
}

fn main() {
    println!("{}", abs(-4));
}
