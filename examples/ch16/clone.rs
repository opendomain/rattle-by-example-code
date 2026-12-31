use std::rc::Rc;

#[derive(Clone, Debug)]
struct Job {
    name: String,
    log: Rc<u8>,
}

fn main() {
    let a = Job { name: "flyer".into(), log: Rc::new(0) };
    let b = a.clone(); // a new String, the same shared counter
    println!("{} {}", b.name, Rc::strong_count(&a.log));
    println!("{b:?}");
}
