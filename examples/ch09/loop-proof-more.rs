fn sum_to(n: u32) -> u64 {
    let mut total = 0u64;
    let mut i = 0u32;
    while i < n {
        // invariant: total == i * (i + 1) / 2
        debug_assert_eq!(total, u64::from(i) * (u64::from(i) + 1) / 2);
        i += 1;
        total += u64::from(i);
    }
    total // here i == n, so total == n * (n + 1) / 2
}

fn main() {
    for n in [0, 1, 10, 1000] {
        println!("{n}: {}", sum_to(n));
    }
}
