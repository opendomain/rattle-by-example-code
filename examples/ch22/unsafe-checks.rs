fn sum_raw(values: &[u32]) -> u64 {
    let start = values.as_ptr();
    let mut total = 0u64;
    for i in 0..values.len() {
        // SAFETY: i < len, so start + i is inside the slice, which is
        // borrowed for the whole loop and so cannot move or change.
        total += u64::from(unsafe { *start.add(i) });
    }
    total
}

fn read_u32(bytes: &[u8]) -> Option<u32> {
    let four: [u8; 4] = bytes.get(..4)?.try_into().ok()?;
    // No unsafe needed, and no alignment to worry about.
    Some(u32::from_le_bytes(four))
}

fn main() {
    println!("{}", sum_raw(&[1, 2, u32::MAX]));
    println!("{:?}", read_u32(&[1, 0, 0, 0, 9]));
    println!("{:?}", read_u32(&[1, 0]));

    let mut list = vec![1u32];
    let room = list.capacity();
    list.reserve(1_000);
    // The buffer had to grow, so any old pointer into it must not be used.
    println!("grew: {}", list.capacity() > room);
}
