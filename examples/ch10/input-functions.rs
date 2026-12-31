fn call<F: Fn(u32) -> u32>(f: F, n: u32) -> u32 {
    f(n)
}

fn double(n: u32) -> u32 {
    n.saturating_mul(2)
}

fn main() {
    println!("{} {}", call(double, 4), call(|n| n + 1, 4));

    let words = ["a", "bb", "ccc"];
    let lengths: Vec<usize> = words.iter().copied().map(str::len).collect();
    let shouted: Vec<String> = words.iter().map(|w| w.to_uppercase()).collect();
    let numbers: Vec<Option<u32>> = lengths.iter().map(|&n| Some(n as u32)).collect();
    println!("{lengths:?} {shouted:?} {numbers:?}");

    let pointer: fn(u32) -> u32 = double; // a plain function pointer
    println!("{}", pointer(21));
}
