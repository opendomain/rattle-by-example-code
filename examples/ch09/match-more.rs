#[derive(Clone, Copy)]
enum Paper {
    A4,
    A3,
    Photo,
}

fn cents(paper: Paper, colour: bool) -> u32 {
    match (paper, colour) {
        (Paper::A4, false) => 10,
        (Paper::A4, true) => 25,
        (Paper::A3, false) => 20,
        (Paper::A3, true) => 50,
        (Paper::Photo, _) => 80, // photo paper costs the same either way
    }
}

fn main() {
    for paper in [Paper::A4, Paper::A3, Paper::Photo] {
        println!("{} {}", cents(paper, false), cents(paper, true));
    }
}
