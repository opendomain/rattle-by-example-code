#[derive(Debug, Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
}

fn main() {
    let on_stack = Point { x: 0.0, y: 0.0 };
    let on_heap: Box<Point> = Box::new(on_stack);
    println!("{} bytes here", size_of_val(&on_stack));
    println!("{} bytes for the box", size_of_val(&on_heap));
    println!("{} bytes behind it", size_of_val(&*on_heap));

    let back: Point = *on_heap; // `*` takes the value out again
    println!("{back:?} {}", back.x + back.y);
}
