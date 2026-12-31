fn judge(point: (i32, i32)) -> String {
    match point {
        (0, 0) => "origin".into(),
        (x, y) if x == y => format!("diagonal at {x}"),
        (x @ -9..=9, y @ -9..=9) => format!("near: {x},{y}"),
        (0, y) | (y, 0) => format!("on an axis, {y} away"),
        _ => "far".into(),
    }
}

fn main() {
    for p in [(0, 0), (4, 4), (2, -3), (0, 40), (50, 60)] {
        println!("{}", judge(p));
    }
}
