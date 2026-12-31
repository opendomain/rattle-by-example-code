#[derive(Debug, Clone, Copy, PartialEq)]
enum Failure {
    Busy,
    NoPaper,
}

impl Failure {
    fn is_temporary(self) -> bool {
        match self {
            Failure::Busy => true,
            Failure::NoPaper => false, // waiting will not help
        }
    }
}

#[derive(Debug)]
struct GaveUp {
    attempts: u32,
    last: Failure,
}

fn retry<T>(
    limit: u32,
    mut action: impl FnMut(u32) -> Result<T, Failure>,
) -> Result<T, GaveUp> {
    let mut attempt = 1;
    loop {
        match action(attempt) {
            Ok(value) => return Ok(value),
            Err(last) if !last.is_temporary() || attempt >= limit => {
                return Err(GaveUp { attempts: attempt, last });
            }
            Err(_) => attempt += 1,
        }
    }
}

fn main() {
    let third_time = retry(5, |n| if n < 3 { Err(Failure::Busy) } else { Ok(n) });
    println!("{third_time:?}");
    for failure in [Failure::Busy, Failure::NoPaper] {
        match retry::<()>(4, |_| Err(failure)) {
            Ok(()) => println!("done"),
            Err(e) => println!("{:?} after {} attempts", e.last, e.attempts),
        }
    }
}
