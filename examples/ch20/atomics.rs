use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

static PRINTED: AtomicU32 = AtomicU32::new(0);
static TABLE: OnceLock<Vec<u32>> = OnceLock::new();

fn table() -> &'static [u32] {
    TABLE.get_or_init(|| (0..10).map(|n| n * n).collect())
}

fn main() {
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..1000 {
                    PRINTED.fetch_add(1, Ordering::Relaxed);
                }
                assert_eq!(table()[3], 9);
            });
        }
    });
    println!("{}", PRINTED.load(Ordering::Relaxed));
    println!("{:?}", &table()[..5]);
}
