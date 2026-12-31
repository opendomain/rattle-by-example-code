fn largest(items: &[u32]) -> Option<&u32> {
    items.iter().max()
}

fn double_all(items: &mut [u32]) {
    for item in items {
        *item *= 2;
    }
}

fn main() {
    let mut list = vec![3, 9, 2];
    let top = largest(&list);
    // list.push(100);   // error[E0502]: `top` still borrows `list`
    println!("{top:?}");

    double_all(&mut list);
    list.push(100); // fine now
    println!("{list:?}");

    let (left, right) = list.split_at_mut(2); // two halves that do not overlap
    left[0] += right[0];
    println!("{list:?}");
}
