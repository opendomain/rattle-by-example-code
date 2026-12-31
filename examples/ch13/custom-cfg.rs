#![allow(unexpected_cfgs)]

fn main() {
    if cfg!(shop_demo) {
        println!("demo mode");
    } else {
        println!("live mode"); // pass `--cfg shop_demo` to rustc to change this
    }
}
