use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Paper {
    A4,
    A3,
}

#[derive(Debug)]
struct Order {
    paper: Paper,
    pages: u16,
}

#[derive(Debug)]
enum BadOrder {
    Shape,
    Paper(String),
    Pages(std::num::ParseIntError),
}

impl FromStr for Paper {
    type Err = BadOrder;
    fn from_str(s: &str) -> Result<Self, BadOrder> {
        match s.to_ascii_lowercase().as_str() {
            "a4" => Ok(Paper::A4),
            "a3" => Ok(Paper::A3),
            _ => Err(BadOrder::Paper(s.to_string())),
        }
    }
}

impl From<std::num::ParseIntError> for BadOrder {
    fn from(e: std::num::ParseIntError) -> Self {
        BadOrder::Pages(e)
    }
}

impl FromStr for Order {
    type Err = BadOrder;
    fn from_str(line: &str) -> Result<Self, BadOrder> {
        let mut words = line.split_whitespace();
        let (Some(paper), Some(pages), None) = (words.next(), words.next(), words.next()) else {
            return Err(BadOrder::Shape);
        };
        Ok(Order { paper: paper.parse()?, pages: pages.parse()? })
    }
}

impl fmt::Display for BadOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BadOrder::Shape => write!(f, "expected: <paper> <pages>"),
            BadOrder::Paper(p) => write!(f, "no paper called '{p}'"),
            BadOrder::Pages(e) => write!(f, "bad page count: {e}"),
        }
    }
}

fn main() {
    for line in ["A4 12", "a3 1", "A5 3", "A4 many", "A4", "A4 70000"] {
        match line.parse::<Order>() {
            Ok(order) => println!("{line:8} -> {} on {:?}", order.pages, order.paper),
            Err(why) => println!("{line:8} -> {why}"),
        }
    }
}
