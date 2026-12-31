fn main() {
    let s = "  Corner Print: naïve café  ";
    let t = s.trim();
    println!("{}", t.to_uppercase());
    println!("{:?}", t.split_once(':'));
    println!("{}", t.replace("Print", "Press"));
    println!("{} {}", t.starts_with("Corner"), t.ends_with('é'));
    println!("{:?}", t.find("naïve"));
    println!("{:?}", t.chars().rev().take(4).collect::<String>());
    println!("{:?}", t.char_indices().nth(16));

    let mut owned = String::new();
    for word in ["a", "b", "c"] {
        owned += word;
        owned.push('-');
    }
    owned.pop();
    println!("{owned} {}", ["x", "y"].concat());
}
