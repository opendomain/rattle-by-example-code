fn smallest_factor(n: u32) -> u32 {
    let mut candidate = 2;
    loop {
        if candidate * candidate > n {
            return n; // `return` leaves the function, loop and all
        }
        if n % candidate == 0 {
            break candidate;
        }
        candidate += 1;
    }
}

fn main() {
    for n in [2, 15, 49, 97] {
        println!("{n}: {}", smallest_factor(n));
    }
    let mut row = 0;
    'rows: loop {
        row += 1;
        let mut column = 0;
        while column < 5 {
            column += 1;
            if column > row {
                continue 'rows; // next row
            }
            if row == 4 {
                break 'rows; // done altogether
            }
            print!("*");
        }
        println!("|");
    }
    println!();
}
