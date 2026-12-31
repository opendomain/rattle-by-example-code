#[derive(Debug)]
struct Account {
    pages: u32,
}

impl Account {
    fn new() -> Self {
        Account { pages: 0 }
    }
    fn pages(&self) -> u32 {
        self.pages
    }
    fn top_up(&mut self, more: u32) {
        self.pages = self.pages.saturating_add(more);
    }
    fn close(self) -> u32 {
        self.pages // `self` by value: the account is gone afterwards
    }
}

fn main() {
    let mut account = Account::new();
    account.top_up(20);
    println!("{} {account:?}", account.pages());
    println!("{}", account.close());
}
