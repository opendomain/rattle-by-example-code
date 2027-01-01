/// Code carried over from Rust. It is still proved safe, and has no contract.
pub fn page_count(jobs: &[u32]) -> u32 {
    let mut total = 0u32;
    for &pages in jobs {
        total = total.wrapping_add(pages);
    }
    total
}
