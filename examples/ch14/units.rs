use std::marker::PhantomData;
use std::ops::{Add, Div};

#[derive(Clone, Copy)]
struct Metre;
#[derive(Clone, Copy)]
struct Second;
struct Speed;

#[derive(Clone, Copy)]
struct Quantity<U> {
    value: f64,
    unit: PhantomData<U>,
}

fn metres(value: f64) -> Quantity<Metre> {
    Quantity { value, unit: PhantomData }
}
fn seconds(value: f64) -> Quantity<Second> {
    Quantity { value, unit: PhantomData }
}

impl<U> Add for Quantity<U> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Quantity { value: self.value + other.value, unit: PhantomData }
    }
}

impl Div<Quantity<Second>> for Quantity<Metre> {
    type Output = Quantity<Speed>;
    fn div(self, time: Quantity<Second>) -> Quantity<Speed> {
        Quantity { value: self.value / time.value, unit: PhantomData }
    }
}

fn main() {
    let distance = metres(90.0) + metres(10.0);
    let speed = distance / seconds(8.0);
    println!("{} metres per second", speed.value);
    // metres(1.0) + seconds(1.0); // error[E0308]
}
