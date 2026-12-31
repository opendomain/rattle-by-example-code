use std::collections::HashMap;

#[derive(Debug)]
enum TopUpError {
    UnknownCustomer(u32),
    TooMuch { limit: u32 },
}

struct Accounts {
    balances: HashMap<u32, u32>,
}

const LIMIT: u32 = 10_000;

impl Accounts {
    // Absence is ordinary and needs no explanation: Option.
    fn balance(&self, id: u32) -> Option<u32> {
        self.balances.get(&id).copied()
    }

    // The caller needs to know why: Result.
    fn top_up(&mut self, id: u32, cents: u32) -> Result<u32, TopUpError> {
        let balance = self
            .balances
            .get_mut(&id)
            .ok_or(TopUpError::UnknownCustomer(id))?;
        let next = balance
            .checked_add(cents)
            .filter(|&n| n <= LIMIT)
            .ok_or(TopUpError::TooMuch { limit: LIMIT })?;
        *balance = next;
        // A broken promise here would be our own bug: assert.
        assert!(*balance <= LIMIT, "a balance passed the limit");
        Ok(next)
    }
}

fn main() {
    let mut accounts = Accounts { balances: HashMap::from([(1, 500)]) };
    println!("{:?} {:?}", accounts.balance(1), accounts.balance(2));
    for (id, cents) in [(1, 250), (2, 10), (1, 9_999)] {
        match accounts.top_up(id, cents) {
            Ok(n) => println!("{id}: now {n}"),
            Err(TopUpError::UnknownCustomer(who)) => println!("no customer {who}"),
            Err(TopUpError::TooMuch { limit }) => println!("over the limit of {limit}"),
        }
    }
    println!("{:?}", accounts.balance(1));
}
