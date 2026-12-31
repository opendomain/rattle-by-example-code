#[must_use]
struct Ticket(u32);

fn redeem(ticket: Ticket) -> u32 {
    let Ticket(number) = ticket;
    number
}

fn main() {
    println!("{}", redeem(Ticket(12)));
}
