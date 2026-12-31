#[cfg(target_arch = "x86_64")]
fn add(a: u64, b: u64) -> u64 {
    let out: u64;
    // SAFETY: adds two registers, touches no memory.
    unsafe {
        std::arch::asm!("mov {o}, {a}", "add {o}, {b}", a = in(reg) a, b = in(reg) b,
                        o = out(reg) out, options(pure, nomem, nostack));
    }
    out
}

#[cfg(not(target_arch = "x86_64"))]
fn add(a: u64, b: u64) -> u64 {
    a.wrapping_add(b)
}

fn main() {
    println!("{}", add(2, 3));
}
