use std::borrow::Cow;

fn main() {
    let good = vec![111, 107];
    let bad = vec![111, 255, 107];

    println!("{:?}", String::from_utf8(good.clone()));
    println!("{}", String::from_utf8(bad.clone()).is_err());

    let lossy: Cow<str> = String::from_utf8_lossy(&bad);
    println!("{} {}", lossy.chars().count(), matches!(lossy, Cow::Owned(_)));
    let clean = String::from_utf8_lossy(&good);
    println!("{} {}", clean, matches!(clean, Cow::Borrowed(_)));

    println!("{:?}", "né".bytes().collect::<Vec<u8>>());
    println!("{:?}", std::str::from_utf8(&[0xc3]).map_err(|e| e.valid_up_to()));
}
