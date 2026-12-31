#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let mut point = Point { x: 0, y: 0 };
    {
        let a = &point;
        let b = &point;
        println!("{} {} {}", a.x, b.y, point.x); // many readers
    }
    {
        let writer = &mut point;
        writer.x = 5;
        writer.y = 2;
        // println!("{}", point.x); // error: `point` is mutably borrowed
        println!("{writer:?}");
    }
    let snapshot = point; // a copy, not a borrow
    point.x += 1;
    println!("{snapshot:?} {point:?}");
}
