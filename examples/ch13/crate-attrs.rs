#![crate_name = "shop_tools"]
#![crate_type = "bin"]
#![warn(missing_docs)]
//! A crate that says what it is.

fn main() {
    println!("{}", option_env!("SHOP_REGION").unwrap_or("no region set"));
    println!("{}", module_path!());
}
