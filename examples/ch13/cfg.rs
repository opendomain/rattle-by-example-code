#[cfg(target_os = "linux")]
fn system() -> &'static str {
    "linux"
}

#[cfg(not(target_os = "linux"))]
fn system() -> &'static str {
    "something else"
}

fn main() {
    println!("{}", system());
    println!("{}", cfg!(target_pointer_width = "64"));
}
