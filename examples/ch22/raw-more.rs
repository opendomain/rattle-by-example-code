fn swap(a: &mut u32, b: &mut u32) {
    let (a, b) = (a as *mut u32, b as *mut u32);
    // SAFETY: both come from `&mut`, so both are valid, aligned and distinct.
    unsafe {
        let held = *a;
        *a = *b;
        *b = held;
    }
}

fn main() {
    let (mut x, mut y) = (1, 2);
    swap(&mut x, &mut y);
    println!("{x} {y}");

    let numbers = [10u32, 20, 30];
    let start = numbers.as_ptr();
    for i in 0..numbers.len() {
        // SAFETY: `i` is less than the length, so the pointer stays inside the array.
        print!("{} ", unsafe { *start.add(i) });
    }
    println!();

    let nothing: *const u32 = std::ptr::null();
    println!("{}", nothing.is_null()); // asking is safe; reading would not be
}
