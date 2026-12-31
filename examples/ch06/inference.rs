fn main() {
    let mut jobs = Vec::new();
    jobs.push(3u8); // now it is a Vec<u8>
    let total: u32 = jobs.iter().map(|&n| u32::from(n)).sum();
    println!("{jobs:?} {total}");
}
