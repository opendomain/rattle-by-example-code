fn take(list: Vec<u32>) -> usize {
    list.len()
}

fn give() -> Vec<u32> {
    vec![1, 2, 3]
}

fn change(mut list: Vec<u32>) -> Vec<u32> {
    list.push(4);
    list // handed back to the caller
}

fn main() {
    let x = 5;
    let y = x; // `u32` is Copy
    println!("{x} {y}");

    let first = give();
    let second = change(first); // `first` is gone, `second` owns the list
    println!("{second:?}");
    println!("{}", take(second));

    let boxes = vec![Box::new(1), Box::new(2)];
    for item in boxes {
        println!("{item}"); // each box is freed at the end of its turn
    }
}
