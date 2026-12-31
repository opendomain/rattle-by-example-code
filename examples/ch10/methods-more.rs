struct Stopwatch {
    laps: Vec<u32>,
}

impl Stopwatch {
    const LIMIT: usize = 3;

    fn new() -> Self {
        Self { laps: Vec::new() }
    }

    fn record(&mut self, seconds: u32) -> bool {
        let room = self.laps.len() < Self::LIMIT;
        if room {
            self.laps.push(seconds);
        }
        room
    }

    fn best(&self) -> Option<u32> {
        self.laps.iter().copied().min()
    }

    fn finish(self) -> Vec<u32> {
        self.laps
    }
}

fn main() {
    let mut watch = Stopwatch::new();
    for seconds in [62, 59, 61, 58] {
        println!("{seconds}: {}", watch.record(seconds));
    }
    println!("{:?}", watch.best());
    println!("{:?}", Stopwatch::finish(watch)); // the same as watch.finish()
}
