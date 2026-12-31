use std::marker::PhantomData;

#[derive(Clone, Copy)]
struct Metres;
#[derive(Clone, Copy)]
struct Feet;

#[derive(Clone, Copy)]
struct Length<U>(f64, PhantomData<U>);

impl<U> std::ops::Add for Length<U> {
    type Output = Length<U>;
    fn add(self, other: Length<U>) -> Length<U> {
        Length(self.0 + other.0, PhantomData)
    }
}

fn main() {
    let a: Length<Metres> = Length(1.5, PhantomData);
    let f: Length<Feet> = Length(2.0, PhantomData);
    println!("{} {}", (a + a).0, (f + f).0);
    // a + f; // error[E0308]: mismatched types
}
