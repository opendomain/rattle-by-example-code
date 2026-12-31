fn total(jobs: &[u8]) -> u32 {
    jobs.iter().map(|&n| u32::from(n)).sum()
}

fn main() {
    let week = [3u8, 0, 8, 1, 4];
    println!("{} {} {}", week.len(), total(&week), total(&week[1..3]));
    println!("{:?} {:?}", week.get(4), week.get(5));
    let zeros = [0u8; 3];
    println!("{zeros:?}");
}
