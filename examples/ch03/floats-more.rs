fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn main() {
    println!("{}", close(0.1 + 0.2, 0.3));
    println!("{} {}", 1.0 / 0.0, -1.0 / 0.0);
    println!("{}", (0.0f64 / 0.0).is_nan());

    let mut readings = [2.5f64, -1.0, 9.25, 0.0];
    readings.sort_by(f64::total_cmp); // a total order, NaN included
    println!("{readings:?}");
    println!("{}", 2.5f64.round());
    println!("{}", (-2.5f64).floor());
    println!("{}", 9.0f64.sqrt());
}
