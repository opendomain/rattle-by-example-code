fn main() {
    let mut s = String::from("héllo");
    s.push_str(", shop");
    println!("{s} {} bytes, {} chars", s.len(), s.chars().count());
    let words: Vec<&str> = s.split(", ").collect();
    println!("{words:?}");
    let raw = r"C:\jobs";
    println!("{raw} {:?}", b"abc");
}
