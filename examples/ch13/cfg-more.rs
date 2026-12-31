#[cfg(all(unix, target_pointer_width = "64"))]
const PLATFORM: &str = "64-bit unix";

#[cfg(not(all(unix, target_pointer_width = "64")))]
const PLATFORM: &str = "something else";

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn separator() -> char {
    '/'
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn separator() -> char {
    '\\'
}

#[cfg_attr(debug_assertions, derive(Debug))] // an attribute that is itself conditional
struct Probe(u8);

fn main() {
    println!("{PLATFORM}");
    println!("jobs{}today", separator());
    if cfg!(debug_assertions) {
        println!("built without optimisation");
    }
    println!("{}", Probe(1).0);
}
