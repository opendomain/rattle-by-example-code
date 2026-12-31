use std::str::FromStr;

#[derive(Debug)]
struct Size {
    width: u16,
    height: u16,
}

impl FromStr for Size {
    type Err = String;
    fn from_str(text: &str) -> Result<Self, String> {
        let (w, h) = text
            .split_once('x')
            .ok_or_else(|| format!("'{text}' has no 'x'"))?;
        let number = |part: &str| {
            part.trim()
                .parse::<u16>()
                .map_err(|e| format!("'{part}': {e}"))
        };
        Ok(Size { width: number(w)?, height: number(h)? })
    }
}

fn main() {
    for text in ["210x297", "210 x 297", "210", "210x-1", "x5"] {
        match text.parse::<Size>() {
            Ok(size) => println!("{}mm by {}mm", size.width, size.height),
            Err(why) => println!("{why}"),
        }
    }
    println!("{:?} {:?}", "true".parse::<bool>(), "ab".parse::<char>().is_err());
}
