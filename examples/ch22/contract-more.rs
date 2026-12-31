/// Splits a slice in two at `mid` without checking.
///
/// # Safety
/// `mid <= items.len()`.
unsafe fn split_unchecked(items: &mut [u8], mid: usize) -> (&mut [u8], &mut [u8]) {
    let len = items.len();
    let start = items.as_mut_ptr();
    // SAFETY: the caller promises `mid <= len`, so the two parts do not overlap.
    unsafe {
        (
            std::slice::from_raw_parts_mut(start, mid),
            std::slice::from_raw_parts_mut(start.add(mid), len - mid),
        )
    }
}

/// The safe wrapper: it checks, so no caller can get it wrong.
fn split(items: &mut [u8], mid: usize) -> Option<(&mut [u8], &mut [u8])> {
    if mid > items.len() {
        return None;
    }
    // SAFETY: checked on the line above.
    Some(unsafe { split_unchecked(items, mid) })
}

fn main() {
    let mut data = [1, 2, 3, 4];
    if let Some((left, right)) = split(&mut data, 1) {
        left[0] += right[0];
    }
    println!("{data:?} {}", split(&mut data, 9).is_none());
}
