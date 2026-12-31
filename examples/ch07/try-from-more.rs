#[derive(Debug, PartialEq)]
enum BadPages {
    Zero,
    TooMany(u32),
}

#[derive(Debug)]
struct Pages(u8);

impl TryFrom<u32> for Pages {
    type Error = BadPages;
    fn try_from(n: u32) -> Result<Self, BadPages> {
        if n == 0 {
            return Err(BadPages::Zero);
        }
        u8::try_from(n).map(Pages).map_err(|_| BadPages::TooMany(n))
    }
}

fn main() {
    let ok: Result<Pages, _> = 12u32.try_into();
    println!("{ok:?}");
    for n in [0, 255, 256] {
        println!("{n}: {:?}", Pages::try_from(n));
    }
    println!("{}", Pages::try_from(0).unwrap_err() == BadPages::Zero);
}
