fn step(state: (bool, u32)) -> &'static str {
    match state {
        (false, _) => "printer is off",
        (true, 0) => "nothing to print",
        (true, 1) => "printing the last page",
        (true, _) => "printing",
    }
}

fn main() {
    for state in [(false, 3), (true, 0), (true, 1), (true, 7)] {
        println!("{}", step(state));
    }
}
