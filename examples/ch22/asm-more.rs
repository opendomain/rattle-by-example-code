#[cfg(target_arch = "x86_64")]
fn count_ones(mut n: u64) -> u64 {
    let mut count: u64;
    // SAFETY: uses only the named registers and no memory.
    unsafe {
        std::arch::asm!(
            "xor {count}, {count}",
            "2:",
            "test {n}, {n}",
            "jz 3f",
            "mov {tmp}, {n}",
            "dec {tmp}",
            "and {n}, {tmp}", // clears the lowest set bit
            "inc {count}",
            "jmp 2b",
            "3:",
            n = inout(reg) n,
            count = out(reg) count,
            tmp = out(reg) _,
            options(nomem, nostack),
        );
    }
    let _ = n;
    count
}

#[cfg(not(target_arch = "x86_64"))]
fn count_ones(n: u64) -> u64 {
    u64::from(n.count_ones())
}

fn main() {
    for n in [0, 1, 0b1011, u64::MAX] {
        println!("{}", count_ones(n));
    }
}
