#[derive(Debug)]
struct Matrix(f32, f32, f32, f32);

fn transpose(Matrix(a, b, c, d): Matrix) -> Matrix {
    Matrix(a, c, b, d) // the pattern in the parameter named the parts
}

fn min_max(items: &[i32]) -> Option<(i32, i32)> {
    let low = *items.iter().min()?;
    let high = *items.iter().max()?;
    Some((low, high))
}

fn main() {
    println!("{:?}", transpose(Matrix(1.1, 1.2, 2.1, 2.2)));
    println!("{:?}", min_max(&[4, -2, 9]));
    println!("{:?}", min_max(&[]));

    let nested = ((1, 'a'), [true, false], "text");
    let ((n, letter), flags, word) = nested;
    println!("{n} {letter} {flags:?} {word}");
    println!("{}", (1, 2) < (1, 3)); // compared element by element
}
