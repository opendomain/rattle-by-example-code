struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("  drop {}", self.0);
    }
}

struct Session {
    _cursor: Noisy,     // declared first, so dropped first
    _connection: Noisy, // outlives the cursor
}

fn open() -> Session {
    let _log = Noisy("log line buffer");
    let temporary = Noisy("password");
    drop(temporary); // as early as possible
    println!("  opened");
    Session {
        _cursor: Noisy("cursor"),
        _connection: Noisy("connection"),
    }
}

fn main() {
    println!("first");
    let session = open();
    let _a = Noisy("a");
    let _b = Noisy("b");
    let _ = Noisy("never bound");
    {
        let _inner = Noisy("inner");
        println!("  in the block");
    }
    let moved = session;
    println!("end of main");
    drop(moved);
    println!("after the session");
}
