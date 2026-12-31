fn main() {
    let value = 4;
    let reference = &value;
    match reference {
        &n => println!("copied out {n}"),
    }
    match *reference {
        n => println!("dereferenced {n}"),
    }

    let mut total = 10;
    match total {
        ref mut n => *n += 1, // `n` is a `&mut` to `total`
    }
    println!("{total}");

    let mut owner = Some(String::from("ada"));
    if let Some(name) = &mut owner {
        name.push_str(" lovelace"); // `name` is a `&mut String`
    }
    println!("{owner:?}");
}
