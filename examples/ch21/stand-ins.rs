use std::cell::RefCell;

pub trait Outbox {
    fn send(&self, to: &str, text: &str) -> bool;
}

/// Tells each customer their job is ready. Returns the names not reached.
pub fn notify<'a>(outbox: &dyn Outbox, ready: &[&'a str]) -> Vec<&'a str> {
    ready
        .iter()
        .copied()
        .filter(|name| !outbox.send(name, "your order is ready"))
        .collect()
}

#[derive(Default)]
pub struct Recorded {
    pub sent: RefCell<Vec<String>>,
    pub refuse: Option<&'static str>,
}

impl Outbox for Recorded {
    fn send(&self, to: &str, text: &str) -> bool {
        if self.refuse == Some(to) {
            return false;
        }
        self.sent.borrow_mut().push(format!("{to}: {text}"));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_is_told() {
        let outbox = Recorded::default();
        assert!(notify(&outbox, &["ada", "bo"]).is_empty());
        assert_eq!(outbox.sent.borrow().len(), 2);
    }

    #[test]
    fn one_failure_does_not_stop_the_rest() {
        let outbox = Recorded { refuse: Some("ada"), ..Recorded::default() };
        assert_eq!(notify(&outbox, &["ada", "bo"]), ["ada"]);
        assert_eq!(outbox.sent.borrow().len(), 1);
    }
}

fn main() {
    let outbox = Recorded::default();
    println!("{:?}", notify(&outbox, &["cy"]));
    println!("{:?}", outbox.sent.borrow());
}
