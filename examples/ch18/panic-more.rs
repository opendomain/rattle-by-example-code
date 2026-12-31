fn average(values: &[u32]) -> u32 {
    assert!(!values.is_empty(), "average of nothing");
    let sum: u64 = values.iter().map(|&v| u64::from(v)).sum();
    (sum / values.len() as u64) as u32
}

fn shape(sides: u8) -> &'static str {
    match sides {
        3 => "triangle",
        4 => "square",
        _ => unreachable!("the caller only passes 3 or 4"),
    }
}

fn main() {
    println!("{}", average(&[2, 4, 9]));
    println!("{}", shape(4));
}
