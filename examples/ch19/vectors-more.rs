fn main() {
    let mut list = Vec::with_capacity(4);
    println!("{} {}", list.len(), list.capacity());
    list.extend([5, 1, 4, 1]);
    list.insert(1, 9);
    println!("{list:?} removed {}", list.remove(0));

    list.sort_unstable();
    list.dedup();
    println!("{list:?} {:?}", list.binary_search(&4));
    list.reverse();
    let tail: Vec<_> = list.split_off(2);
    println!("{list:?} {tail:?}");
    println!("{:?}", list.iter().chain(&tail).collect::<Vec<_>>());
    for n in list.drain(..) {
        print!("{n};");
    }
    println!(" now {}", list.len());
}
