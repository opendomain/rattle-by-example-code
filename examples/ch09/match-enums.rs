enum Payment {
    Cash(u32),
    Card { cents: u32, approved: bool },
    Voucher(Option<u32>),
}

fn receipt(payment: &Payment) -> String {
    use Payment::*;
    match payment {
        Cash(0) => "nothing paid".into(),
        Cash(cents) => format!("cash {cents}"),
        Card { approved: false, .. } => "card refused".into(),
        Card { cents, .. } => format!("card {cents}"),
        Voucher(Some(value)) if *value >= 100 => "large voucher".into(),
        Voucher(Some(value)) => format!("voucher {value}"),
        Voucher(None) => "blank voucher".into(),
    }
}

fn main() {
    for p in [
        Payment::Cash(0),
        Payment::Card { cents: 40, approved: true },
        Payment::Card { cents: 40, approved: false },
        Payment::Voucher(Some(500)),
        Payment::Voucher(None),
    ] {
        println!("{}", receipt(&p));
    }
}
