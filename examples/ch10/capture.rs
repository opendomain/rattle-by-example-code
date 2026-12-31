fn main() {
    let title = String::from("flyer");
    let show = || println!("{title}"); // shared borrow
    show();
    println!("{title}"); // still fine

    let mut copies = vec![1];
    let mut add = || copies.push(2); // mutable borrow
    add();
    add();
    println!("{copies:?}"); // `add` is not used again

    let owner = String::from("ada");
    let hand_over = || owner; // the body returns it, so it is captured by value
    let received: String = hand_over();
    println!("{received}");

    let number = 7;
    let copy = move || number + 1; // `move` copies a `Copy` value
    println!("{} {number}", copy());
}
