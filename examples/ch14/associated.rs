trait Container {
    type Item;
    fn first(&self) -> Option<&Self::Item>;
}

struct Stack(Vec<u8>);

impl Container for Stack {
    type Item = u8;
    fn first(&self) -> Option<&u8> {
        self.0.first()
    }
}

fn show<C: Container>(c: &C)
where
    C::Item: std::fmt::Debug,
{
    println!("{:?}", c.first());
}

fn main() {
    show(&Stack(vec![4, 5]));
}
