fn main() {
    let boxed = Box::new(5u32);
    println!("{boxed}");
    let mut owned = boxed; // moved into a mutable binding
    *owned += 1;
    println!("{owned}");

    let report = String::from("draft");
    let finished = finish(report);
    println!("{finished}");
}

fn finish(mut text: String) -> String {
    text.push_str(", final");
    text
}
