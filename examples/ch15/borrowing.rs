fn len(list: &Vec<u8>) -> usize {
    list.len()
}

fn add(list: &mut Vec<u8>) {
    list.push(9);
}

fn main() {
    let mut list = vec![1];
    let (a, b) = (&list, &list);
    println!("{} {}", len(a), len(b));
    add(&mut list); // `a` and `b` are no longer used
    println!("{list:?}");
}
