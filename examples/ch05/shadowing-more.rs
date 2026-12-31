fn main() {
    let value = 10;
    for _ in 0..3 {
        let value = value * 2; // a new one each turn, from the outer one
        print!("{value} ");
    }
    println!("{value}");

    let report = {
        let value = "text now";
        value.len()
    };
    println!("{report} {value}");
}
