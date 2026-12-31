/// # Safety
/// `index` must be less than `items.len()`.
unsafe fn get(items: &[u8], index: usize) -> u8 {
    // SAFETY: the caller promises the bound.
    unsafe { *items.get_unchecked(index) }
}

fn main() {
    let items = [4, 5, 6];
    // SAFETY: 1 < 3.
    println!("{}", unsafe { get(&items, 1) });
}
