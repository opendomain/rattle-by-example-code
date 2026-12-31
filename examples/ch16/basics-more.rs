trait Product {
    const UNIT: &'static str;

    fn named(name: &str) -> Self;
    fn name(&self) -> &str;
    fn cents(&self) -> u32;

    fn line(&self) -> String {
        format!("{} {} per {}", self.name(), self.cents(), Self::UNIT)
    }
}

struct Poster(String);
struct Flyer(String);

impl Product for Poster {
    const UNIT: &'static str = "sheet";
    fn named(name: &str) -> Self {
        Poster(name.into())
    }
    fn name(&self) -> &str {
        &self.0
    }
    fn cents(&self) -> u32 {
        250
    }
}

impl Product for Flyer {
    const UNIT: &'static str = "hundred";
    fn named(name: &str) -> Self {
        Flyer(name.into())
    }
    fn name(&self) -> &str {
        &self.0
    }
    fn cents(&self) -> u32 {
        900
    }
    fn line(&self) -> String {
        format!("{} (bulk)", self.0)
    }
}

fn make<P: Product>(name: &str) -> String {
    P::named(name).line()
}

fn main() {
    println!("{}", make::<Poster>("gig"));
    println!("{}", make::<Flyer>("sale"));
}
