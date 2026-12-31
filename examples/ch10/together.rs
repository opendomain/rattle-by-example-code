struct Order {
    pages: u32,
    colour: bool,
    member: bool,
}

type Rule = Box<dyn Fn(&Order, u32) -> u32>;

fn base(order: &Order) -> u32 {
    let each = if order.colour { 25 } else { 10 };
    order.pages.saturating_mul(each)
}

fn member_discount(percent: u32) -> Rule {
    Box::new(move |order, cents| {
        if order.member { cents - cents / 100 * percent } else { cents }
    })
}

fn minimum(floor: u32) -> Rule {
    Box::new(move |_, cents| cents.max(floor))
}

fn bulk(threshold: u32, off: u32) -> Rule {
    Box::new(move |order, cents| {
        if order.pages >= threshold { cents.saturating_sub(off) } else { cents }
    })
}

fn price(order: &Order, rules: &[(&str, Rule)]) -> (u32, Vec<String>) {
    let mut trail = vec![format!("base {}", base(order))];
    let total = rules.iter().fold(base(order), |cents, (name, rule)| {
        let after = rule(order, cents);
        if after != cents {
            trail.push(format!("{name} {after}"));
        }
        after
    });
    (total, trail)
}

fn main() {
    let rules = [
        ("member", member_discount(10)),
        ("bulk", bulk(100, 150)),
        ("minimum", minimum(50)),
    ];
    let orders = [
        Order { pages: 1, colour: false, member: false },
        Order { pages: 40, colour: true, member: true },
        Order { pages: 200, colour: false, member: true },
    ];
    for order in &orders {
        let (total, trail) = price(order, &rules);
        println!("{total:5}  ({})", trail.join(", "));
    }
}
