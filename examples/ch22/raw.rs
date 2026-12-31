fn main() {
    let pages = 7u32;
    let pointer = &pages as *const u32; // making a pointer is safe
    // SAFETY: `pointer` comes from a live reference to a `u32`.
    let copy = unsafe { *pointer }; // reading through it is not
    println!("{copy}");
}
