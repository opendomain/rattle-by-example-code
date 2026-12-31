fn expensive() -> u32 {
    println!("computing a fallback");
    99
}

fn main() {
    let have = Some(1);
    let none: Option<u32> = None;

    println!("{:?} {:?}", have.or(Some(2)), none.or(Some(2)));
    println!("{}", have.unwrap_or(expensive())); // computed even though unused
    println!("{}", have.unwrap_or_else(expensive)); // not computed
    println!("{:?}", none.or_else(|| Some(expensive())));

    let mut slot = None;
    slot.get_or_insert(5);
    slot.get_or_insert(6);
    println!("{slot:?}");
}
