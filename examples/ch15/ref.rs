fn main() {
    let mut point = (1, 2);
    {
        let (ref mut x, _) = point;
        *x += 10;
    }
    println!("{point:?}");
}
