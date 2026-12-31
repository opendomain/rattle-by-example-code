fn main() {
    let lines = ["1", "two", "3"];
    let good: Vec<u32> = lines.iter().filter_map(|s| s.parse().ok()).collect();
    println!("{good:?}");
    let all: Result<Vec<u32>, _> = lines.iter().map(|s| s.parse::<u32>()).collect();
    println!("stops at the first error: {}", all.is_err());
    let (ok, bad): (Vec<_>, Vec<_>) =
        lines.iter().map(|s| s.parse::<u32>()).partition(Result::is_ok);
    println!("{} good, {} bad", ok.len(), bad.len());
}
