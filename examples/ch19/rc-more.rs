use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Log {
    lines: RefCell<Vec<String>>,
}

fn main() {
    let log = Rc::new(Log { lines: RefCell::new(vec![]) });
    let counter = Rc::clone(&log);
    let kiosk = Rc::clone(&log);
    counter.lines.borrow_mut().push("counter: open".into());
    kiosk.lines.borrow_mut().push("kiosk: open".into());
    println!("{:?}", log.lines.borrow());

    let weak: Weak<Log> = Rc::downgrade(&log);
    println!("{} {}", Rc::strong_count(&log), Rc::weak_count(&log));
    drop((counter, kiosk, log));
    println!("{}", weak.upgrade().is_none());
}
