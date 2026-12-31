fn totals(lines: &[&str]) -> u32 {
    let mut sum = 0;
    for line in lines {
        let [name, amount] = line.split(' ').collect::<Vec<_>>()[..] else {
            println!("bad shape: '{line}'");
            continue;
        };
        let Ok(amount) = amount.parse::<u32>() else {
            println!("bad number for {name}");
            continue;
        };
        sum += amount;
    }
    sum
}

fn main() {
    println!("{}", totals(&["ada 5", "bo", "cy x", "di 7"]));
}
