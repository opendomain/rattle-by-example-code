const MOST_COPIES: u32 = 1_000;
const MOST_PAGES: u32 = 500;

#[derive(Debug, PartialEq)]
enum Refused {
    Copies(u32),
    Pages(u32),
    Empty,
}

/// Returns the sheets needed. Every input is checked before any arithmetic.
fn sheets(copies: u32, pages: u32, both_sides: bool) -> Result<u32, Refused> {
    if copies == 0 || pages == 0 {
        return Err(Refused::Empty);
    }
    if copies > MOST_COPIES {
        return Err(Refused::Copies(copies));
    }
    if pages > MOST_PAGES {
        return Err(Refused::Pages(pages));
    }
    let per_copy = if both_sides { pages.div_ceil(2) } else { pages };
    Ok(copies * per_copy) // at most 500_000, so it cannot overflow
}

fn main() {
    for (copies, pages, both) in [(2, 5, true), (0, 5, false), (u32::MAX, 2, false), (1, 501, true)] {
        println!("{:?}", sheets(copies, pages, both));
    }
    assert_eq!(sheets(MOST_COPIES, MOST_PAGES, false), Ok(500_000));
}
