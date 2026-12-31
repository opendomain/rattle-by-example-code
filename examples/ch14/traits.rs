trait Consume<T> {
    fn consume(self, other: T);
}

struct Token;
struct Sink;

impl<T> Consume<T> for Sink {
    fn consume(self, _other: T) {
        println!("both gone");
    }
}

fn main() {
    Sink.consume(Token);
}
