fn main() {
    let pages = [3u32, 0, 8, 1];
    println!("{}", pages.iter().any(|&p| p == 0));
    println!("{:?}", pages.iter().find(|&&p| p > 2));
    println!("{:?}", pages.iter().position(|&p| p == 8));
    let odd_squares: u32 = (1..)
        .map(|n| n * n)
        .take_while(|&sq| sq < 100)
        .filter(|sq| sq % 2 == 1)
        .sum();
    println!("{odd_squares}");
}
