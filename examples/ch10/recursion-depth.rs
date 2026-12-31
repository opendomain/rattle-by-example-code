enum Folder {
    File(u64),
    Dir(Vec<Folder>),
}

fn size(f: &Folder) -> u64 {
    match f {
        Folder::File(n) => *n,
        Folder::Dir(items) => items.iter().map(size).sum(),
    }
}

/// The same walk with an explicit list of work, so depth is not limited by the stack.
fn size_without_recursion(root: &Folder) -> u64 {
    let mut total = 0;
    let mut pending = vec![root];
    while let Some(next) = pending.pop() {
        match next {
            Folder::File(n) => total += n,
            Folder::Dir(items) => pending.extend(items),
        }
    }
    total
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn main() {
    use Folder::{Dir, File};
    let tree = Dir(vec![File(3), Dir(vec![File(4), Dir(vec![]), File(5)]), File(1)]);
    println!("{} {}", size(&tree), size_without_recursion(&tree));
    println!("{}", gcd(1_071, 462));
}
