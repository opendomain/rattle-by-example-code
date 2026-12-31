fn is_square(n: u32) -> bool {
    n.isqrt() * n.isqrt() == n
}

fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    move |a| g(f(a))
}

fn main() {
    let limit = 500;

    let mut by_loop = 0;
    for n in 1.. {
        if n * n >= limit {
            break;
        }
        if is_square(n * n) && n % 2 == 1 {
            by_loop += n * n;
        }
    }

    let by_chain: u32 = (1..)
        .map(|n| n * n)
        .take_while(|&sq| sq < limit)
        .filter(|sq| sq % 2 == 1)
        .fold(0, |sum, sq| sum + sq);

    println!("{by_loop} {by_chain}");
    let shout = compose(|s: &str| s.to_uppercase(), |s: String| s + "!");
    println!("{}", shout("open"));
}
