#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug)]
struct Rectangle {
    top_left: Point,
    bottom_right: Point,
}

impl Rectangle {
    fn area(&self) -> u64 {
        let Point { x: left, y: top } = self.top_left;
        let Point { x: right, y: bottom } = self.bottom_right;
        u64::from(right.abs_diff(left)) * u64::from(top.abs_diff(bottom))
    }
}

fn main() {
    let origin = Point { x: 0, y: 0 };
    let sheet = Rectangle {
        top_left: Point { x: origin.x, y: 297 },
        bottom_right: Point { x: 210, ..origin },
    };
    println!("{sheet:?}");
    println!("{}", sheet.area());
}
