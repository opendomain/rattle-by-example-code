struct Pages(u8);

impl TryFrom<u32> for Pages {
    type Error = &'static str;
    fn try_from(n: u32) -> Result<Self, Self::Error> {
        match u8::try_from(n) {
            Ok(0) => Err("empty job"),
            Ok(n) => Ok(Pages(n)),
            Err(_) => Err("too long"),
        }
    }
}

fn main() {
    for n in [3, 0, 900] {
        match Pages::try_from(n) {
            Ok(pages) => println!("{} pages", pages.0),
            Err(why) => println!("{why}"),
        }
    }
}
